use svg::Node;
use svg::node::element::{Definitions, Element};

const SHADOW_OPACITY: f32 = 0.03;
const SHADOW_SPREAD: f32 = 1.0;

pub fn render_shadow() -> Definitions {
    let mut drop_shadow = Element::new("feDropShadow");
    drop_shadow.assign("dx", 0);
    drop_shadow.assign("dy", 0);
    drop_shadow.assign("stdDeviation", SHADOW_SPREAD);
    drop_shadow.assign("flood-color", "black");
    drop_shadow.assign("flood-opacity", SHADOW_OPACITY);

    // filter wrapper
    let mut shadow = Element::new("filter");
    shadow.assign("id", "shadow");
    shadow.assign("x", "-30%");
    shadow.assign("y", "-30%");
    shadow.assign("width", "150%");
    shadow.assign("height", "150%");
    shadow.append(drop_shadow);

    let defs = Definitions::new().add(shadow);
    defs
}
