// The shared `support` module also feeds the visual_picker example, so some of
// its helpers are intentionally unused from this entry point.
#![allow(dead_code)]

#[path = "support/mod.rs"]
mod support;

use bevy::prelude::*;

fn main() {
    support::install_demo_action_resolver();

    let mut app = App::new();
    support::configure_demo_app(&mut app, support::DEMO_WINDOW_TITLE);
    app.run();
}

#[cfg(test)]
mod tests {
    use super::support;
    use beuvy::parse_declarative_ui_asset;

    #[test]
    fn declarative_vue_bilingual_page_parses() {
        support::install_demo_action_resolver();
        let page_source = support::page_source();
        let asset = parse_declarative_ui_asset(page_source)
            .expect("bilingual declarative page should parse");
        let language = asset
            .root_state
            .iter()
            .find(|state| state.name == "language")
            .expect("page should declare language state");
        assert!(
            matches!(
                &language.value,
                beuvy::DeclarativeLiteral::String(value) if value == "en"
            ),
            "language should default to en"
        );
        assert!(
            page_source.contains("let language = \"en\""),
            "page source should keep language initial value"
        );
        let main_pos = page_source.find("<main").expect("page should contain main");
        let header_pos = page_source
            .find("<header")
            .expect("page should contain header");
        let section_pos = page_source
            .find("<section")
            .expect("page should contain content region");
        let footer_pos = page_source
            .find("<footer")
            .expect("page should contain footer");
        assert!(
            main_pos < header_pos && header_pos < section_pos && section_pos < footer_pos,
            "page shell order should be main, header, section, footer"
        );
        assert!(
            page_source.contains("w-full h-full"),
            "page shell should fill viewport"
        );
        assert!(
            page_source.contains("flex-1"),
            "content region should flex to fill"
        );
        assert!(
            page_source.contains("min-h-0"),
            "content region should allow flex shrink"
        );
        assert!(
            page_source.contains("overflow-y-scroll"),
            "content region should scroll independently"
        );
        assert!(
            page_source.contains("language = 'zh'"),
            "page should switch to chinese"
        );
        assert!(
            page_source.contains("language = 'en'"),
            "page should switch back to english"
        );
        assert!(
            page_source.contains("language === 'en'"),
            "page should toggle english branch"
        );
        assert!(
            page_source.contains("language === 'zh'"),
            "page should toggle chinese branch"
        );
        assert!(
            page_source.contains("v-model"),
            "page should keep search binding"
        );
        assert!(
            page_source.contains("setStatus"),
            "page should keep status action"
        );
        assert!(page_source.contains("table"), "page should keep table");
        assert!(
            page_source.contains("caption"),
            "page should keep table caption"
        );
        assert!(
            page_source.contains("colspan"),
            "page should keep table colspan"
        );
        assert!(
            page_source.contains(r#"type="date""#),
            "page should demonstrate date picker syntax"
        );
        assert!(
            page_source.contains(r#"type="time""#),
            "page should demonstrate time picker syntax"
        );
        assert!(
            !page_source.contains("datetime-local"),
            "page must not use unsupported datetime-local"
        );
        assert!(
            page_source.contains(r#"name="trip-date""#),
            "date picker should carry a form name"
        );
        assert!(
            page_source.contains(r#"name="trip-time""#),
            "time picker should carry a form name"
        );
        assert!(
            page_source.contains(r#"v-model="ui.trip_date""#),
            "date picker should bind trip date"
        );
        assert!(
            page_source.contains(r#"v-model="ui.trip_time""#),
            "time picker should bind trip time"
        );
        assert!(
            page_source.contains(r#"min="2024-01-01""#),
            "date picker should declare min bound"
        );
        assert!(
            page_source.contains(r#"max="2024-12-31""#),
            "date picker should declare max bound"
        );
        assert!(
            page_source.contains(r#"min="08:00""#),
            "time picker should declare min bound"
        );
        assert!(
            page_source.contains(r#"max="18:00""#),
            "time picker should declare max bound"
        );
        assert!(
            page_source.contains(r#"step="900""#),
            "time picker should declare step"
        );
        assert!(
            page_source.contains(r#"value="2024-06-01""#),
            "page should demonstrate static picker value"
        );
        assert!(
            page_source.contains("disabled"),
            "page should demonstrate disabled picker"
        );
        for tag in ["<header", "<footer"] {
            let start = page_source.find(tag).expect("shell tag should exist");
            let end = page_source[start..]
                .find('>')
                .expect("shell tag should close");
            let opening = &page_source[start..start + end];
            assert!(
                !opening.contains("rounded-panel"),
                "shell tag {tag} should not use panel card style"
            );
        }
    }
}
