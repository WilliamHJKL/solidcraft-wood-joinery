//! The thirteen joints: each entry reads its fields, plans with its module and cuts the boards.

use super::*;

pub(super) fn mortise_tenon(params: &str) -> Result<String, PluginError> {
    let p: Value = serde_json::from_str(params).map_err(|e| invalid("params", e.to_string()))?;
    let Pair { first: rail, second: stile, a: rail_box, b: stile_box, volume_b: stile_volume, moved, .. } =
        pair(&p, ("rail", "stile"), boards::align_end)?;
    let variant = match p.get("variant") {
        None | Some(Value::Null) => Variant::Classic,
        Some(v) => v
            .as_str()
            .map(choice)
            .and_then(Variant::parse)
            .ok_or_else(|| invalid("variant", "expected classic, haunched, through or bridle"))?,
    };
    let options = Options {
        variant,
        thickness: length(&p, "thickness")?,
        length: length(&p, "length")?,
        shoulder: length(&p, "shoulder")?,
        haunch_width: length(&p, "haunch_width")?,
        haunch_depth: length(&p, "haunch_depth")?,
        glue_relief: length(&p, "glue_relief")?,
        clearance: length(&p, "clearance")?,
        offset: length(&p, "offset")?,
        double: flag(&p, "double", false)?,
        position: match p.get("position").filter(|v| !v.is_null() && v.as_str() != Some("")) {
            None => Position::Centre,
            Some(v) => v.as_str().map(choice).and_then(Position::parse).ok_or_else(|| invalid("position", "expected centre, low or high"))?,
        },
        pegs: count(&p, "pegs")?.unwrap_or(0),
        peg_diameter: length(&p, "peg_diameter")?,
        drawbore: length(&p, "drawbore")?.unwrap_or(0.0),
        wedges: count(&p, "wedges")?.unwrap_or(0),
        wedge_thickness: length(&p, "wedge_thickness")?,
        no_grain: flag(&p, "no_grain", false)?,
        no_flare: !flag(&p, "flare", true)?,
    };

    let faces = Faces { rail: flats(&rail), stile: flats(&stile) };
    let plan = plan_on(rail_box, stile_box, &faces, &options).map_err(|reason| invalid("rail", reason))?;

    let mut sizes = json!({
        "variant": variant.name(),
        "rail": rail,
        "stile": stile,
        "tenon_thickness_mm": plan.thickness,
        "tenon_length_mm": plan.length,
        "tenon_width_mm": plan.width,
        "shoulder_mm": plan.shoulder,
        "glue_relief_mm": plan.glue_relief,
        "mortise_depth_mm": plan.mortise_depth,
    });
    if plan.twins > 1 {
        sizes["twin_tenons"] = json!(plan.twins);
    }
    if let Some((width, depth)) = plan.haunch {
        sizes["haunch_width_mm"] = json!(width);
        sizes["haunch_depth_mm"] = json!(depth);
    }
    if plan.slope > 0.01 {
        sizes["stile_slope_deg"] = json!((plan.slope * 100.0).round() / 100.0);
    }
    sizes["shoulder_fitted"] = json!(plan.fit.is_some());
    // A shoulder made to follow the stile: the gap filled, then the stile cut from the rail.
    if let Some(fit) = &plan.fit {
        add(&fit.block, "join", &rail, "Shoulder fit")?;
        run(
            "solid.combine",
            json!({ "target": rail, "tools": [stile], "operation": "cut", "keep_tools": true, "name": "Shoulder fit trim" }),
        )?;
    }
    // Before cutting: another hollow too near the mortise (a square stile only: a sloping one
    // does not fill its box).
    let near = if plan.slope > 0.01 { None } else { near_hollow(&stile, &stile_box, &plan.mortise, crate::joint::wall_between(plan.thickness))? };
    // A haunch, or the stub between twin tenons, is named a haunch.
    let haunch = |i: usize| plan.short[i];
    for (i, block) in plan.tenon.iter().enumerate() {
        add(block, "join", &rail, if haunch(i) { "Haunch" } else { "Tenon" })?;
    }
    for (i, block) in plan.mortise.iter().enumerate() {
        add(block, "cut", &stile, if haunch(i) { "Haunch mortise" } else { "Mortise" })?;
    }
    // A wedged mortise flares toward the far face, and the tenon is spread to fill it.
    if !plan.flares.is_empty() {
        let tool = free_names("Flare tool", 1)?.remove(0);
        for (flare, name) in plan.flares.iter().zip(free_names("Flare", plan.flares.len())?) {
            body_from(&flare.blank, &name, "Flare")?;
            slanted_cut(&name, &flare.side, &tool, "Flare side")?;
            let (target, operation) = if flare.cut { (&stile, "cut") } else { (&rail, "join") };
            run("solid.combine", json!({ "target": target, "tools": [name], "operation": operation, "name": if flare.cut { "Mortise flare" } else { "Tenon flare" } }))?;
        }
        sizes["flare_mm"] = json!(plan.flare);
    }
    let spread: Vec<Block> = plan.tenon.iter().copied().chain(plan.flares.iter().filter(|f| !f.cut).map(|f| f.blank)).collect();
    let rail_before = plan.fit.map_or(rail_box, |fit| fit.rail);
    landed(&[(&rail, Want::Bounds(grown(&rail_before, &spread))), (&stile, Want::Cut(stile_volume))])?;
    hide(rail_box, stile_box, plan.mortise.iter().map(mark::of_block).collect());
    // Each peg: a hole through the stile and the tenon, then the peg itself.
    for (peg, name) in plan.pegs.iter().zip(free_names("Peg", plan.pegs.len())?) {
        let mut out = peg.base;
        out[peg.axis] -= boards::OVERCUT;
        let hole = Bore { base: out, axis: peg.axis, dir: 1.0, diameter: peg.diameter, height: peg.height + 2.0 * boards::OVERCUT };
        match peg.tenon_base {
            None => bore(&hole, json!({ "operation": "cut", "targets": [stile, rail] }), "Peg hole")?,
            // Draw-bored: the hole in the tenon sits nearer the shoulder than the one in the stile.
            Some(at) => {
                bore(&hole, json!({ "operation": "cut", "targets": [stile] }), "Peg hole")?;
                let mut at = at;
                at[peg.axis] -= boards::OVERCUT;
                bore(&Bore { base: at, ..hole }, json!({ "operation": "cut", "targets": [rail] }), "Drawbore hole")?;
            }
        }
        let body = Bore { base: peg.base, axis: peg.axis, dir: 1.0, diameter: peg.diameter, height: peg.height };
        bore(&body, json!({ "operation": "new", "body_name": name }), "Peg")?;
    }
    sizes["pegs"] = json!(plan.pegs.len());
    // Each wedge: a block with its two sides sloped to a point, which then cuts its own slot in
    // the end of the tenon and stays as a body.
    let tools = free_names("Wedge tool", 2)?;
    for (wedge, name) in plan.wedges.iter().zip(free_names("Wedge", plan.wedges.len())?) {
        body_from(&wedge.blank, &name, "Wedge")?;
        for (side, tool) in wedge.sides.iter().zip(&tools) {
            slanted_cut(&name, side, tool, "Wedge side")?;
        }
        run("solid.combine", json!({ "target": rail, "tools": [name], "operation": "cut", "keep_tools": true, "name": "Wedge slot" }))?;
    }
    sizes["wedges"] = json!(plan.wedges.len());

    sizes["moved_rail_mm"] = json!(moved);
    let mut warnings = plan.warnings.clone();
    warnings.extend(near);
    for w in &warnings {
        warn(w);
    }
    sizes["warnings"] = json!(warnings);
    Ok(sizes.to_string())
}

pub(super) fn groove(params: &str) -> Result<String, PluginError> {
    let p: Value = serde_json::from_str(params).map_err(|e| invalid("params", e.to_string()))?;
    let typed = named(&p, "body")?;
    let (board, face) = match p.get("face").filter(|f| !f.is_null() && f.as_str() != Some("")) {
        Some(face) => {
            let face = face
                .as_str()
                .map(choice)
                .and_then(groove::Face::parse)
                .ok_or_else(|| invalid("face", "expected +x, -x, +y, -y, +z or -z"))?;
            let board = match typed {
                Some(board) => board,
                None => match selected_bodies()?.as_slice() {
                    [board] => board.clone(),
                    _ => return Err(invalid("body", "type the name of the board, or select it alone")),
                },
            };
            (board, face)
        }
        None => {
            let (board, face) = picked_face()?;
            if typed.is_some_and(|name| name != board) {
                return Err(invalid("face", "the selected face is not on the board that is named"));
            }
            (board, face)
        }
    };
    resolved("body", json!(board));
    resolved("face", json!(format!("{}{}", if face.high { '+' } else { '-' }, ['x', 'y', 'z'][face.axis])));
    let mut options = groove::Options {
        width: length(&p, "width")?,
        depth: length(&p, "depth")?,
        offset: length(&p, "offset")?,
        stop_start: length(&p, "stop_start")?,
        stop_end: length(&p, "stop_end")?,
        along: match p.get("along").filter(|a| !a.is_null() && a.as_str() != Some("")) {
            None => None,
            Some(a) => Some(a.as_str().map(choice).and_then(groove::axis).ok_or_else(|| invalid("along", "expected x, y or z"))?),
        },
    };
    // A panel that goes in the groove gives its width (its thickness plus the clearance) and,
    // unless an offset is typed, its place. Its name is kept, not the sizes: an update measures
    // the panel again, so the groove follows a panel that changed thickness or moved.
    let panel = named(&p, "panel")?;
    if panel.is_some() && options.width.is_some() {
        return Err(invalid("width", "give the width or the panel, not both: with a panel, the width is its thickness plus the clearance"));
    }
    if panel.as_deref() == Some(board.as_str()) {
        return Err(invalid("panel", "the panel must be another body than the board"));
    }
    let mut bodies = vec![("body", board.as_str())];
    if let Some(panel) = &panel {
        bodies.push(("panel", panel.as_str()));
    }
    known(&bodies)?;
    square(&bodies[..1])?;
    let names: Vec<&str> = bodies.iter().map(|(_, name)| *name).collect();
    let measured = run("inspect.measure", json!({ "bodies": names }))?;
    let stock = bbox(&measured, &board)?;
    if let Some(panel) = &panel {
        resolved("panel", json!(panel));
        let clearance = length(&p, "clearance")?.unwrap_or(0.2);
        let (width, offset) = groove::to_panel(stock, face, options.along, bbox(&measured, panel)?, clearance)
            .map_err(|reason| invalid("panel", format!("the panel `{panel}`: {reason}")))?;
        options.width = Some(width);
        options.offset = options.offset.or(Some(offset));
    }
    let plan = groove::plan(stock, face, &options).map_err(|reason| invalid("body", reason))?;
    add(&plan.cut, "cut", &board, "Groove")?;
    landed(&[(&board, Want::Cut(volume(&measured, &board)?))])?;
    Ok(json!({
        "body": board,
        "panel": panel,
        "width_mm": plan.width,
        "depth_mm": plan.depth,
        "length_mm": plan.length,
    })
    .to_string())
}

/// The one face that is selected: its body, and which side of the bounding box it is.
pub(super) fn picked_face() -> Result<(String, groove::Face), PluginError> {
    let hint = "choose a face in the list, or select one flat face of the board";
    let items = selection(true)?;
    let [item] = items.as_slice() else {
        return Err(invalid("face", format!("{hint} ({} items selected)", items.len())));
    };
    let board = item.get("body").and_then(Value::as_str);
    let normal = item.get("surface").and_then(|s| s.get("normal")).and_then(Value::as_array);
    let (Some("face"), Some(board), Some(normal)) = (item.get("type").and_then(Value::as_str), board, normal) else {
        return Err(invalid("face", hint));
    };
    let n: Vec<f64> = normal.iter().filter_map(Value::as_f64).collect();
    let axis = (0..n.len().min(3)).find(|&a| n[a].abs() > 0.999_999);
    match (n.len(), axis) {
        (3, Some(axis)) => Ok((board.to_owned(), groove::Face { axis, high: n[axis] > 0.0 })),
        _ => Err(invalid("face", "the selected face must be flat and square to the X, Y or Z axis")),
    }
}

pub(super) fn half_lap(params: &str) -> Result<String, PluginError> {
    let p: Value = serde_json::from_str(params).map_err(|e| invalid("params", e.to_string()))?;
    let Pair { first, second, mut a, b, volume_a, volume_b, mut moved } = pair(&p, ("first", "second"), lap::align)?;
    // Boards edge to edge or end to end: the first slides over the second by the overlap.
    if let Some(by) = lap::slide(&a, &b, length(&p, "overlap")?, flag(&p, "align", false)?).map_err(|reason| invalid("overlap", reason))? {
        run("solid.move", json!({ "bodies": [first], "translate": mm3(by) }))?;
        for i in 0..3 {
            a.min[i] += by[i];
            a.max[i] += by[i];
            moved[i] += by[i];
        }
        landed(&[(&first, Want::Bounds(a))])?;
    }
    let options = lap::Options { depth: length(&p, "depth")?, flip: flag(&p, "flip", false)? };
    let plan = lap::plan(a, b, &options).map_err(|reason| invalid("first", reason))?;
    add(&plan.cut_first, "cut", &first, "Half lap")?;
    add(&plan.cut_second, "cut", &second, "Half lap")?;
    landed(&[(&first, Want::Cut(volume_a)), (&second, Want::Cut(volume_b))])?;
    Ok(json!({
        "first": first,
        "second": second,
        "thickness_mm": plan.thickness,
        "depth_first_mm": plan.depth_first,
        "depth_second_mm": plan.depth_second,
        "moved_first_mm": moved,
    })
    .to_string())
}

pub(super) fn dowels(params: &str) -> Result<String, PluginError> {
    let p: Value = serde_json::from_str(params).map_err(|e| invalid("params", e.to_string()))?;
    let Pair { first, second, a, b, volume_a, volume_b, moved } = pair(&p, ("first", "second"), boards::align_end)?;
    let options = dowel::Options {
        diameter: length(&p, "diameter")?,
        length: length(&p, "length")?,
        count: count(&p, "count")?,
        spacing: spacing(&p)?,
        glue_relief: length(&p, "glue_relief")?,
    };
    let with_bodies = flag(&p, "dowel_bodies", true)?;
    let plan = dowel::plan(a, b, &options).map_err(|reason| invalid("first", reason))?;
    for hole in &plan.holes_first {
        bore(hole, json!({ "operation": "cut", "targets": [first] }), "Dowel hole")?;
    }
    for hole in &plan.holes_second {
        bore(hole, json!({ "operation": "cut", "targets": [second] }), "Dowel hole")?;
    }
    landed(&[(&first, Want::Cut(volume_a)), (&second, Want::Cut(volume_b))])?;
    hide(a, b, plan.dowels.iter().map(mark::of_bore).collect());
    if with_bodies {
        for (peg, name) in plan.dowels.iter().zip(free_names("Dowel", plan.dowels.len())?) {
            bore(peg, json!({ "operation": "new", "body_name": name }), "Dowel")?;
        }
    }
    Ok(json!({
        "first": first,
        "second": second,
        "count": plan.dowels.len(),
        "diameter_mm": plan.diameter,
        "length_mm": plan.length,
        "in_first_mm": plan.in_first,
        "in_second_mm": plan.in_second,
        "dowel_bodies": with_bodies,
        "moved_first_mm": moved,
    })
    .to_string())
}

pub(super) fn box_joint(params: &str) -> Result<String, PluginError> {
    let p: Value = serde_json::from_str(params).map_err(|e| invalid("params", e.to_string()))?;
    let Pair { first, second, a, b, volume_b, moved, .. } = pair(&p, ("first", "second"), finger::align)?;
    let options = finger::Options { count: count(&p, "count")?, swap: flag(&p, "swap", false)?, clearance: length(&p, "clearance")? };
    let plan = finger::plan(a, b, &options).map_err(|reason| invalid("first", reason))?;
    for socket in &plan.sockets {
        add(socket, "cut", &second, "Finger socket")?;
    }
    for finger in &plan.fingers {
        add(finger, "join", &first, "Finger")?;
    }
    landed(&[(&first, Want::Bounds(grown(&a, &plan.fingers))), (&second, Want::Cut(volume_b))])?;
    Ok(json!({
        "first": first,
        "second": second,
        "count": plan.count,
        "fingers_on_first": plan.fingers.len(),
        "finger_width_mm": plan.finger_width,
        "finger_length_mm": plan.finger_length,
        "moved_first_mm": moved,
    })
    .to_string())
}

pub(super) fn loose_tenon(params: &str) -> Result<String, PluginError> {
    let p: Value = serde_json::from_str(params).map_err(|e| invalid("params", e.to_string()))?;
    let Pair { first, second, a, b, volume_a, volume_b, moved } = pair(&p, ("first", "second"), boards::align_end)?;
    let domino = domino_field(&p)?;
    let fit = fit_field(&p, loose::Fit::Medium)?;
    let with_bodies = flag(&p, "tenon_bodies", true)?;
    let options = loose::Options {
        thickness: length(&p, "thickness")?,
        width: length(&p, "width")?,
        length: length(&p, "length")?,
        count: count(&p, "count")?,
        glue_relief: length(&p, "glue_relief")?,
        domino,
        fit,
        bodies: with_bodies,
    };
    // A miter already cut between these boards leaves their boxes overlapping at the corner, and
    // the tenons would be placed by the boxes, along the inner edge of one board instead of
    // across the cut (#12). The miter's own spline or keys go across the cut.
    if mitered(&first, &second)? {
        return Err(invalid(
            "first",
            format!(
                "`{first}` and `{second}` are joined by a miter, and loose tenons would not go across it; give the miter Dominos, a spline or keys, or delete the miter first"
            ),
        ));
    }
    let plan = loose::plan(a, b, &options).map_err(|reason| invalid("first", reason))?;
    let (label, body) = if domino.is_some() { ("Domino mortise", "Domino") } else { ("Loose tenon mortise", "Loose tenon") };
    for mortise in &plan.mortises_first {
        cut_shape(mortise, &first, label)?;
    }
    for mortise in &plan.mortises_second {
        cut_shape(mortise, &second, label)?;
    }
    landed(&[(&first, Want::Cut(volume_a)), (&second, Want::Cut(volume_b))])?;
    let shape_box = |s: &loose::Shape| match s {
        loose::Shape::Square(block) => mark::of_block(block),
        loose::Shape::Rounded { core, ends } => ends.iter().fold(mark::of_block(core), |u, e| mark::union(&u, &mark::of_bore(e))),
    };
    // The mortises in both boards, end to end: the tenon that fills them.
    hide(a, b, plan.mortises_first.iter().zip(&plan.mortises_second).map(|(x, y)| mark::union(&shape_box(x), &shape_box(y))).collect());
    if with_bodies {
        for (tenon, name) in plan.tenons.iter().zip(free_names(body, plan.tenons.len())?) {
            match tenon {
                loose::Shape::Square(block) => body_from(block, &name, body)?,
                loose::Shape::Rounded { core, ends } => {
                    body_from(core, &name, body)?;
                    for end in ends {
                        bore(end, json!({ "operation": "join", "targets": [name] }), &format!("{body} end"))?;
                    }
                }
            }
        }
    }
    Ok(json!({
        "first": first,
        "second": second,
        "count": plan.tenons.len(),
        "thickness_mm": plan.thickness,
        "width_mm": plan.width,
        "width_second_mm": plan.width_second,
        "length_mm": plan.length,
        "domino": domino.map(|d| format!("{}x{}", d.thickness, d.length)),
        "in_first_mm": plan.in_first,
        "in_second_mm": plan.in_second,
        "tenon_bodies": with_bodies,
        "moved_first_mm": moved,
    })
    .to_string())
}

pub(super) fn housing(params: &str) -> Result<String, PluginError> {
    let p: Value = serde_json::from_str(params).map_err(|e| invalid("params", e.to_string()))?;
    let Pair { first, second, a, b, volume_b, moved, .. } = pair(&p, ("first", "second"), boards::align_end)?;
    let options = housing::Options {
        depth: length(&p, "depth")?,
        stop_start: length(&p, "stop_start")?,
        stop_end: length(&p, "stop_end")?,
        slope: number(&p, "slope")?,
        clearance: length(&p, "clearance")?,
    };
    let plan = housing::plan(a, b, &options).map_err(|reason| invalid("first", reason))?;
    match &plan.sides {
        None => {
            add(&plan.socket, "cut", &second, "Housing")?;
            add(&plan.tongue, "join", &first, "Housing tongue")?;
        }
        // A sliding dovetail: the tongue is a body of its own, its two sides cut at the slope.
        // It cuts its housing in the side, then becomes part of the shelf.
        Some((sides, _)) => {
            let name = free_names("Dovetail", 1)?.remove(0);
            body_from(&plan.tongue, &name, "Dovetail tongue")?;
            for (side, tool) in sides.iter().zip(free_names("Dovetail tool", 2)?) {
                slanted_cut(&name, side, &tool, "Dovetail side")?;
            }
            run("solid.combine", json!({ "target": second, "tools": [name], "operation": "cut", "keep_tools": true, "name": "Dovetail housing" }))?;
            run("solid.combine", json!({ "target": first, "tools": [name], "operation": "join", "name": "Dovetail tongue" }))?;
        }
    }
    landed(&[(&first, Want::Bounds(grown(&a, &[plan.tongue]))), (&second, Want::Cut(volume_b))])?;
    Ok(json!({
        "first": first,
        "second": second,
        "depth_mm": plan.depth,
        "width_mm": plan.width,
        "neck_mm": plan.sides.map_or(plan.width, |(_, neck)| neck),
        "length_mm": plan.length,
        "moved_first_mm": moved,
    })
    .to_string())
}

/// The `domino` field: none for `custom` (Loose tenon), `none` or `auto` (Miter: the size left to
/// the plugin).
pub(super) fn domino_field(p: &Value) -> Result<Option<loose::Domino>, PluginError> {
    match p.get("domino").and_then(Value::as_str).map(choice) {
        None | Some("") | Some("custom") | Some("none") | Some("auto") => Ok(None),
        Some(name) => Ok(Some(loose::domino(name).ok_or_else(|| {
            let names: Vec<&str> = loose::DOMINOS.iter().map(|(n, _)| *n).collect();
            invalid("domino", format!("no Domino `{name}`; the sizes are {}", names.join(", ")))
        })?)),
    }
}

/// The `domino_fit` field, the second mortise's width setting.
pub(super) fn fit_field(p: &Value, default: loose::Fit) -> Result<loose::Fit, PluginError> {
    match p.get("domino_fit").and_then(Value::as_str).map(choice) {
        None | Some("") => Ok(default),
        Some("tight") => Ok(loose::Fit::Tight),
        Some("medium") => Ok(loose::Fit::Medium),
        Some("wide") => Ok(loose::Fit::Wide),
        Some(other) => Err(invalid("domino_fit", format!("`{other}` is not a width: tight, medium or wide"))),
    }
}

/// Rounded shapes as new bodies, turned as `turn` is: Dominos, or their mortises before they cut.
pub(super) fn turned_shapes(shapes: &[loose::Shape], prefix: &str, turn: &Tool, label: &str) -> Result<Vec<String>, PluginError> {
    let names = free_names(prefix, shapes.len())?;
    for (shape, name) in shapes.iter().zip(&names) {
        match shape {
            loose::Shape::Square(block) => body_from(block, name, label)?,
            loose::Shape::Rounded { core, ends } => {
                body_from(core, name, label)?;
                for end in ends {
                    bore(end, json!({ "operation": "join", "targets": [name] }), &format!("{label} end"))?;
                }
            }
        }
    }
    run(
        "solid.move",
        json!({ "bodies": names, "origin": mm3(turn.origin), "axis": turn.axis, "angle": r(turn.angle), "name": format!("{label} turn") }),
    )?;
    Ok(names)
}

/// Whether a miter made by this plugin, still in the timeline, joins these two boards.
pub(super) fn mitered(first: &str, second: &str) -> Result<bool, PluginError> {
    let mut kept = Joints::load()?;
    let miters: Vec<usize> = (0..kept.list().len())
        .filter(|&i| kept.list()[i].get("entry").and_then(Value::as_str) == Some("miter"))
        .collect();
    if miters.is_empty() {
        return Ok(false);
    }
    let live = kept.live()?;
    let same = |a: &str, b: &str| a.trim() == b.trim();
    Ok(miters.into_iter().filter(|i| live.contains(i)).any(|i| {
        let boards = kept.boards(i);
        boards.len() == 2
            && ((same(&boards[0], first) && same(&boards[1], second)) || (same(&boards[0], second) && same(&boards[1], first)))
    }))
}

pub(super) fn miter(params: &str) -> Result<String, PluginError> {
    let p: Value = serde_json::from_str(params).map_err(|e| invalid("params", e.to_string()))?;
    let Pair { first, second, a, b, volume_a, volume_b, moved } = pair(&p, ("first", "second"), finger::align)?;
    let domino = domino_field(&p)?;
    // "By the board thickness": the plugin picks the Domino (see `miter::plan`).
    let domino_auto = p.get("domino").and_then(Value::as_str).map(choice) == Some("auto");
    let keys = count(&p, "keys")?.unwrap_or(0);
    let options = miter::Options {
        spline: length(&p, "spline")?,
        spline_depth: length(&p, "spline_depth")?,
        keys,
        domino,
        domino_auto,
        // Festool's mitered frames: the first mortise tight, the second tight or wider.
        fit: fit_field(&p, loose::Fit::Tight)?,
        domino_count: if domino.is_some() || domino_auto { count(&p, "count")? } else { None },
        bodies: flag(&p, "tenon_bodies", true)?,
    };
    let plan = miter::plan(a, b, &options).map_err(|reason| invalid("first", reason))?;
    let names = free_names("Miter tool", 2)?;
    let mut grown_by = [0.0; 2];
    let boards = [(&first, plan.extend_first, plan.tool_first), (&second, plan.extend_second, plan.tool_second)];
    for (i, (board, extend, tool)) in boards.into_iter().enumerate() {
        if let Some(block) = extend {
            add(&block, "join", board, "Miter extension")?;
            // The extension laps a hair into the board: only what lies outside it is new wood.
            grown_by[i] = block.size[0] * block.size[1] * block.size[2] * 0.9;
        }
        slanted_cut(board, &tool, &names[i], "Miter")?;
    }
    landed(&[(&first, Want::Cut(volume_a + grown_by[0])), (&second, Want::Cut(volume_b + grown_by[1]))])?;
    // A loose spline, or keys: each a body turned square to the cut, which then cuts its slot in
    // both boards.
    let names = free_names(if keys > 0 { "Miter key" } else { "Miter spline" }, plan.splines.len())?;
    for ((body, _), name) in plan.splines.iter().zip(names) {
            body_from(&body.block, &name, "Miter spline")?;
        run(
            "solid.move",
            json!({ "bodies": [name], "origin": mm3(body.origin), "axis": body.axis, "angle": r(body.angle), "name": "Miter spline turn" }),
        )?;
        for board in [&first, &second] {
            run("solid.combine", json!({ "target": board, "tools": [name], "operation": "cut", "keep_tools": true, "name": "Spline slot" }))?;
        }
    }
    // Dominos: each board's mortises, turned square to the cut, then cut from it; the Dominos.
    let mut domino_bodies = Vec::new();
    if let Some(d) = &plan.dominos {
        for (board, mortises) in [(&first, &d.mortises_first), (&second, &d.mortises_second)] {
            let tools = turned_shapes(mortises, "Domino mortise", &d.turn, "Domino mortise")?;
            run("solid.combine", json!({ "target": board, "tools": tools, "operation": "cut", "name": "Domino mortise" }))?;
        }
        if !d.bodies.is_empty() {
            domino_bodies = turned_shapes(&d.bodies, "Domino", &d.turn, "Domino")?;
        }
    }
    // The slots come after the landing check: they must not cut a board in two either.
    whole([first.as_str(), second.as_str()].into_iter())?;
    Ok(json!({
        "first": first,
        "second": second,
        "dominos": plan.dominos.as_ref().map_or(0, |d| d.mortises_first.len()),
        "domino": plan.domino.filter(|_| plan.dominos.is_some()).map(|d| format!("{}x{}", d.thickness, d.length)),
        "domino_bodies": domino_bodies,
        // A row along the corner of a box: where it crosses the cut, from the outer corner.
        "domino_from_outer_corner_mm": plan.dominos.as_ref().filter(|d| !d.along_cut).map(|d| r(d.across)),
        "spline": !plan.splines.is_empty(),
        "keys": keys,
        "angle_deg": plan.angle,
        "extended_first": plan.extend_first.is_some(),
        "extended_second": plan.extend_second.is_some(),
        "moved_first_mm": moved,
    })
    .to_string())
}

pub(super) fn tongue_groove(params: &str) -> Result<String, PluginError> {
    let p: Value = serde_json::from_str(params).map_err(|e| invalid("params", e.to_string()))?;
    let Pair { first, second, a, b, volume_a, volume_b, moved } = pair(&p, ("first", "second"), boards::align_end)?;
    let options = tongue::Options {
        thickness: length(&p, "thickness")?,
        depth: length(&p, "depth")?,
        glue_relief: length(&p, "glue_relief")?,
        spline: flag(&p, "spline", false)?,
    };
    let plan = tongue::plan(a, b, &options).map_err(|reason| invalid("first", reason))?;
    let mut spline = None;
    add(&plan.groove, "cut", &second, "Groove")?;
    match &plan.groove_first {
        // A loose spline: both boards grooved, then the strip as a body of its own.
        Some(groove) => {
            add(groove, "cut", &first, "Groove")?;
            landed(&[(&first, Want::Cut(volume_a)), (&second, Want::Cut(volume_b))])?;
            let name = free_names("Spline", 1)?.remove(0);
            body_from(&plan.tongue, &name, "Spline")?;
            spline = Some(name);
        }
        None => {
            add(&plan.tongue, "join", &first, "Tongue")?;
            landed(&[(&first, Want::Bounds(grown(&a, &[plan.tongue]))), (&second, Want::Cut(volume_b))])?;
        }
    }
    Ok(json!({
        "first": first,
        "second": second,
        "spline": spline,
        "bastard": plan.bastard,
        "thickness_mm": plan.thickness,
        "depth_mm": plan.depth,
        "groove_depth_mm": plan.groove_depth,
        "length_mm": plan.length,
        "moved_first_mm": moved,
    })
    .to_string())
}

pub(super) fn scarf(params: &str) -> Result<String, PluginError> {
    let p: Value = serde_json::from_str(params).map_err(|e| invalid("params", e.to_string()))?;
    let Pair { first, second, mut a, b, volume_a, volume_b, mut moved } = pair(&p, ("first", "second"), scarf::align)?;
    // Boards end to end that only meet: the first slides over the second by the slope's length.
    if let Some(by) = scarf::slide(&a, &b, number(&p, "slope")?, flag(&p, "align", false)?).map_err(|reason| invalid("slope", reason))? {
        run("solid.move", json!({ "bodies": [first], "translate": mm3(by) }))?;
        for i in 0..3 {
            a.min[i] += by[i];
            a.max[i] += by[i];
            moved[i] += by[i];
        }
        landed(&[(&first, Want::Bounds(a))])?;
    }
    let options = scarf::Options { flip: flag(&p, "flip", false)?, key: flag(&p, "key", false)?, key_width: length(&p, "key_width")? };
    let plan = scarf::plan(a, b, &options).map_err(|reason| invalid("first", reason))?;
    match &plan.tabled {
        None => {
            let names = free_names("Scarf tool", 2)?;
            slanted_cut(&first, &plan.tool_first, &names[0], "Scarf")?;
            slanted_cut(&second, &plan.tool_second, &names[1], "Scarf")?;
        }
        // A tabled scarf: two steps cut from each board, and the key between them.
        Some(tabled) => {
            for block in &tabled.cuts_first {
                add(block, "cut", &first, "Scarf table")?;
            }
            for block in &tabled.cuts_second {
                add(block, "cut", &second, "Scarf table")?;
            }
        }
    }
    landed(&[(&first, Want::Cut(volume_a)), (&second, Want::Cut(volume_b))])?;
    if let Some(tabled) = &plan.tabled {
        body_from(&tabled.key, &free_names("Scarf key", 1)?.remove(0), "Scarf key")?;
    }
    Ok(json!({
        "first": first,
        "second": second,
        "length_mm": plan.length,
        "slope": plan.slope,
        "tabled": plan.tabled.is_some(),
        "moved_first_mm": moved,
    })
    .to_string())
}

pub(super) fn dovetail(params: &str) -> Result<String, PluginError> {
    let p: Value = serde_json::from_str(params).map_err(|e| invalid("params", e.to_string()))?;
    let Pair { first, second, a, b, volume_b, moved, .. } = pair(&p, ("first", "second"), finger::align)?;
    let style = match p.get("style") {
        None | Some(Value::Null) => dovetail::Style::default(),
        Some(v) => v
            .as_str()
            .map(choice)
            .and_then(dovetail::Style::parse)
            .ok_or_else(|| invalid("style", "expected cabinetmaker or joiner"))?,
    };
    let options = dovetail::Options {
        style,
        count: count(&p, "count")?,
        slope: number(&p, "slope")?,
        pin: length(&p, "pin")?,
        lap: length(&p, "lap")?,
        wood: wood(&p)?,
    };
    let plan = dovetail::plan(a, b, &options).map_err(|reason| invalid("first", reason))?;
    let tools = free_names("Dovetail tool", 2)?;
    let blanks: Vec<Block> = plan.tails.iter().map(|tail| tail.blank).collect();
    for (tail, name) in plan.tails.iter().zip(free_names("Dovetail", plan.tails.len())?) {
        // The tail as a body of its own: a block, with its two sides cut at the slope.
        body_from(&tail.blank, &name, "Dovetail blank")?;
        for (side, tool) in tail.sides.iter().zip(&tools) {
            slanted_cut(&name, side, tool, "Dovetail side")?;
        }
        // It cuts its socket in the pin board, then becomes part of the tail board.
        run("solid.combine", json!({ "target": second, "tools": [name], "operation": "cut", "keep_tools": true, "name": "Dovetail socket" }))?;
        run("solid.combine", json!({ "target": first, "tools": [name], "operation": "join", "name": "Dovetail" }))?;
    }
    landed(&[(&first, Want::Bounds(grown(&a, &blanks))), (&second, Want::Cut(volume_b))])?;
    for w in &plan.warnings {
        warn(w);
    }
    Ok(json!({
        "first": first,
        "second": second,
        "tails": plan.tails.len(),
        "warnings": plan.warnings,
        "style": plan.style.name(),
        "slope": plan.slope,
        "pin_mm": plan.pin,
        "edge_pin_mm": plan.edge_pin,
        "tail_wide_mm": plan.tail_wide,
        "tail_narrow_mm": plan.tail_narrow,
        "tail_length_mm": plan.tail_length,
        "moved_first_mm": moved,
    })
    .to_string())
}

pub(super) fn screws(params: &str) -> Result<String, PluginError> {
    let p: Value = serde_json::from_str(params).map_err(|e| invalid("params", e.to_string()))?;
    let Pair { first, second, mut a, b, volume_a, volume_b, mut moved } = pair(&p, ("first", "second"), boards::align_end)?;
    // The boards themselves, not their boxes: pins or dowels that are part of a body and stick
    // out of a face would put the screws' faces at their tips.
    let (faces_a, faces_b) = (faced(&first), faced(&second));
    let (rounds_a, rounds_b) = (rounds(&first), rounds(&second));
    let (mut wood_a, wood_b) = (boards::trimmed(&a, &faces_a), boards::trimmed(&b, &faces_b));
    let radii = |r: &[screw::Round]| r.iter().map(|r| r.radius).collect::<Vec<_>>();
    let pinned = |raw: &Aabb, wood: &Aabb, faces, r: &[screw::Round]| raw == wood || boards::only_pins(raw, wood, faces, &radii(r));
    let overlap = |x: &Aabb, y: &Aabb| (0..3).all(|i| x.min[i].max(y.min[i]) < x.max[i].min(y.max[i]) - 1e-6);
    // Pins of one board in holes of the other are no tenon: the boards are screwed by their faces.
    let only_pinned = !overlap(&wood_a, &wood_b) && pinned(&a, &wood_a, &faces_a, &rounds_a) && pinned(&b, &wood_b, &faces_b, &rounds_b);
    // Boards whose boxes overlap but whose wood does not are joined already (a tenon, a lap):
    // their boxes no longer tell where their faces meet.
    if overlap(&a, &b) && !only_pinned {
        let found = run("inspect.interference", json!({ "bodies": [first, second] }))?;
        let shared: f64 = found.get("interferences").and_then(Value::as_array).into_iter().flatten().filter_map(|i| i.get("volume_mm3").and_then(Value::as_f64)).sum();
        if shared < 1.0 {
            return Err(invalid(
                "first",
                format!("`{first}` and `{second}` are already joined (a tenon, a lap…); screw them before cutting that joint, or pick two boards that lie face on face"),
            ));
        }
    }
    // Boards with their faces the same way, overlapping seen from above: the first is laid on the second.
    if let Some(by) = screw::stack(&wood_a, &wood_b, flag(&p, "align", false)?).map_err(|reason| invalid("first", reason))? {
        run("solid.move", json!({ "bodies": [first], "translate": mm3(by) }))?;
        for i in 0..3 {
            a.min[i] += by[i];
            a.max[i] += by[i];
            wood_a.min[i] += by[i];
            wood_a.max[i] += by[i];
            moved[i] += by[i];
        }
        landed(&[(&first, Want::Bounds(a))])?;
    }
    let options = screw::Options {
        diameter: length(&p, "diameter")?,
        length: length(&p, "length")?,
        count: count(&p, "count")?,
        spacing: spacing(&p)?,
        countersink: Some(flag(&p, "countersink", true)?),
        wood: wood(&p)?,
    };
    let mut round = rounds_a;
    round.extend(rounds_b);
    let plan = screw::plan_among(wood_a, wood_b, &options, &round).map_err(|reason| invalid("first", reason))?;
    for hole in &plan.clearance {
        bore(hole, json!({ "operation": "cut", "targets": [first] }), "Screw clearance hole")?;
    }
    for sink in &plan.sinks {
        let mut axis = [0.0; 3];
        axis[sink.axis] = sink.dir;
        run(
            "solid.cone",
            json!({
                "base": sink.base.map(r),
                "axis": axis,
                "diameter": mm(sink.diameter),
                "top_diameter": mm(sink.top_diameter),
                "height": mm(sink.height),
                "operation": "cut",
                "targets": [first],
                "name": "Countersink",
            }),
        )?;
    }
    for hole in &plan.pilots {
        bore(hole, json!({ "operation": "cut", "targets": [second] }), "Screw pilot hole")?;
    }
    landed(&[(&first, Want::Cut(volume_a)), (&second, Want::Cut(volume_b))])?;
    Ok(json!({
        "first": first,
        "second": second,
        "count": plan.pilots.len(),
        "diameter_mm": plan.diameter,
        "length_mm": plan.length,
        "clearance_diameter_mm": plan.clearance_diameter,
        "pilot_diameter_mm": plan.pilot_diameter,
        "pilot_depth_mm": plan.pilot_depth,
        "countersink_depth_mm": plan.sink_depth,
        "moved_first_mm": moved,
    })
    .to_string())
}

pub(super) fn biscuits(params: &str) -> Result<String, PluginError> {
    let p: Value = serde_json::from_str(params).map_err(|e| invalid("params", e.to_string()))?;
    let Pair { first, second, a, b, volume_a, volume_b, moved } = pair(&p, ("first", "second"), boards::align_end)?;
    let size = match p.get("size").filter(|v| !v.is_null() && v.as_str() != Some("")) {
        None => None,
        Some(v) => Some(
            v.as_u64()
                .or_else(|| v.as_str().map(choice).and_then(|s| s.parse().ok()))
                .and_then(|k| u32::try_from(k).ok())
                .ok_or_else(|| invalid("size", "expected 0, 10 or 20"))?,
        ),
    };
    let options = biscuit::Options { size, count: count(&p, "count")?, spacing: spacing(&p)? };
    let with_bodies = flag(&p, "biscuit_bodies", true)?;
    let plan = biscuit::plan(a, b, &options).map_err(|reason| invalid("first", reason))?;
    for slot in &plan.slots_first {
        bore(slot, json!({ "operation": "cut", "targets": [first] }), "Biscuit slot")?;
    }
    for slot in &plan.slots_second {
        bore(slot, json!({ "operation": "cut", "targets": [second] }), "Biscuit slot")?;
    }
    landed(&[(&first, Want::Cut(volume_a)), (&second, Want::Cut(volume_b))])?;
    hide(a, b, plan.pieces());
    if with_bodies {
        // A biscuit is what the two discs of the blade share.
        let names = free_names("Biscuit", plan.slots_first.len())?;
        for ((one, other), name) in plan.slots_first.iter().zip(&plan.slots_second).zip(names) {
            bore(one, json!({ "operation": "new", "body_name": name }), "Biscuit")?;
            bore(other, json!({ "operation": "intersect", "targets": [name] }), "Biscuit")?;
        }
    }
    Ok(json!({
        "first": first,
        "second": second,
        "count": plan.slots_first.len(),
        "size": plan.size,
        "depth_mm": plan.depth,
        "slot_length_mm": plan.slot_length,
        "biscuit_bodies": with_bodies,
        "moved_first_mm": moved,
    })
    .to_string())
}
