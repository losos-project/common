//! The rules over small pieces of interface code.

use crate::design::rule::{Breach, DesignRule};
use crate::design::{settings::Settings, source::SourceCheck};

fn rules(body: &str) -> Vec<DesignRule> {
    let source = format!("fn draw() {{ {body} }}");
    let file = syn::parse_file(&source).expect("parses");
    SourceCheck::check(&file, &Settings::default())
        .iter()
        .map(Breach::rule)
        .collect()
}

#[test]
fn gray_text_is_found_however_it_is_made() {
    for body in [
        "div().text_color(t.muted_foreground)",
        "typography::muted(text)",
        "div().text_color(look.dim())",
        "div().text_color(t.foreground.opacity(0.6))",
        "label.color(Color::Muted)",
    ] {
        assert_eq!(rules(body), [DesignRule::GrayText], "{body}");
    }
    assert_eq!(rules("div().bg(t.muted.opacity(0.5))"), []);
}

#[test]
fn a_size_that_ignores_touch_is_found() {
    for body in [
        "div().gap(px(8.0))",
        "div().p(px(if phone { 8.0 } else { 12.0 }))",
        "div().h(px(36.0))",
        "div().text_size(rems(0.8))",
        "div().gap_2()",
        "div().text_sm()",
    ] {
        assert_eq!(rules(body), [DesignRule::FixedSize], "{body}");
    }
    for body in [
        "div().gap(Measure::space(8.0))",
        "div().w(px(220.0))",
        "div().h(px(1.0))",
        "div().h(px(height))",
        "div().p_0().h_full().mx_auto()",
        "div().rounded(px(4.0)).border_b_1()",
    ] {
        assert_eq!(rules(body), [], "{body}");
    }
}

#[test]
fn colours_fonts_bars_and_frames() {
    assert_eq!(rules("rgb(0x0c_4a6e)"), [DesignRule::FixedColor]);
    assert_eq!(rules("gpui::white()"), [DesignRule::FixedColor]);
    assert_eq!(rules("rgb(value)"), []);
    assert_eq!(rules("a.font_family(\"Inter\")"), [DesignRule::FixedFont]);
    assert_eq!(rules("a.font_family(fonts.sans)"), []);
    assert_eq!(rules("a.overflow_y_scroll()"), [DesignRule::BareScroll]);
    assert_eq!(rules("a.border_1()"), [DesignRule::OwnFrame]);
    assert_eq!(rules("a.shadow_md()"), [DesignRule::OwnFrame]);
}

#[test]
fn a_tick_box_and_a_check_mark_are_found() {
    assert_eq!(rules("Checkbox::new(id)"), [DesignRule::TickBox]);
    assert_eq!(rules("a.role(Role::CheckBox)"), [DesignRule::TickBox]);
    assert_eq!(rules("Icon::new(IconName::Check)"), [DesignRule::TickBox]);
    assert_eq!(rules("t!(\"✓ Saved\")"), [DesignRule::TickBox]);
    // How a menu says that an entry is on, which it draws as a switch.
    assert_eq!(rules("a.role(Role::MenuItemCheckBox)"), []);
    assert_eq!(rules("IconName::CheckDouble; IconName::Dot"), []);
}

#[test]
fn a_macros_strings_are_read_once() {
    let address = DesignRule::HardcodedAddress;
    assert_eq!(rules("format!(\"https://a.org/{id}\")"), [address]);
    assert_eq!(rules("quote!(let a = \"https://a.org\";)"), [address]);
    let drawn = rules("vec![div().gap(px(4.0))]");
    assert_eq!(drawn, [DesignRule::FixedSize]);
}

#[test]
fn tests_and_docs_may_say_what_they_like() {
    let source = "#[doc = \"https://a.org\"] fn main() {}\n\
                  #[cfg(all(test, unix))] mod a { fn b() { c(\"/tmp/x\") } }\n\
                  #[test] fn d() { e(\"/tmp/x\") }";
    let file = syn::parse_file(source).expect("parses");
    let breaches = SourceCheck::check(&file, &Settings::default());
    assert_eq!(breaches, Vec::<Breach>::new());
}

#[test]
fn a_breach_names_its_line() {
    let file = syn::parse_file("fn main() {\n    a(\"/tmp\");\n}").expect("parses");
    let breaches = SourceCheck::check(&file, &Settings::default());
    assert_eq!(breaches[0].line(), 2);
    assert_eq!(breaches[0].what(), "\"/tmp\"");
}
