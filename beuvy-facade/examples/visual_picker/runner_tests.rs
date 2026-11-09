//! Headless App coverage for production runner and real JSON.

use crate::{capture, driver, manifest, runner};
use bevy::prelude::*;
use bevy::render::view::window::screenshot::ScreenshotCaptured;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq)]
enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

impl Json {
    fn get(&self, key: &str) -> Option<&Json> {
        if let Self::Obj(pairs) = self {
            pairs.iter().find(|(k, _)| k == key).map(|(_, v)| v)
        } else {
            None
        }
    }

    fn as_str(&self) -> Option<&str> {
        if let Self::Str(s) = self {
            Some(s)
        } else {
            None
        }
    }

    fn as_f64(&self) -> Option<f64> {
        if let Self::Num(n) = self {
            Some(*n)
        } else {
            None
        }
    }

    fn as_arr(&self) -> Option<&[Json]> {
        if let Self::Arr(items) = self {
            Some(items)
        } else {
            None
        }
    }
}

struct Cursor<'a> {
    bytes: &'a [u8],
    pos: usize,
}

fn parse_json(text: &str) -> Result<Json, String> {
    let mut cursor = Cursor {
        bytes: text.as_bytes(),
        pos: 0,
    };
    cursor.ws();
    let value = cursor.value()?;
    cursor.ws();
    if cursor.pos != cursor.bytes.len() {
        return Err("trailing content".to_string());
    }
    Ok(value)
}

impl Cursor<'_> {
    fn ws(&mut self) {
        while self.pos < self.bytes.len() {
            if !(self.bytes[self.pos] as char).is_whitespace() {
                break;
            }
            self.pos += 1;
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn expect(&mut self, byte: u8) -> Result<(), String> {
        if self.peek() == Some(byte) {
            self.pos += 1;
            Ok(())
        } else {
            Err("expected byte".to_string())
        }
    }

    fn value(&mut self) -> Result<Json, String> {
        self.ws();
        match self.peek() {
            Some(b'"') => Ok(Json::Str(self.string()?)),
            Some(b'{') => self.object(),
            Some(b'[') => self.array(),
            Some(b't') => self.word("true", Json::Bool(true)),
            Some(b'f') => self.word("false", Json::Bool(false)),
            Some(b'n') => self.word("null", Json::Null),
            Some(b'-') | Some(b'0'..=b'9') => self.number(),
            _ => Err("unexpected value".to_string()),
        }
    }

    fn word(&mut self, word: &str, value: Json) -> Result<Json, String> {
        let end = self.pos + word.len();
        if self.bytes.get(self.pos..end) == Some(word.as_bytes()) {
            self.pos = end;
            Ok(value)
        } else {
            Err("invalid literal".to_string())
        }
    }

    fn number(&mut self) -> Result<Json, String> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        let mut digits = 0;
        while matches!(self.peek(), Some(b'0'..=b'9')) {
            self.pos += 1;
            digits += 1;
        }
        if self.peek() == Some(b'.') {
            self.pos += 1;
            let mut frac = 0;
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
                frac += 1;
            }
            if frac == 0 {
                return Err("bad fraction".to_string());
            }
        }
        if digits == 0 {
            return Err("bad number".to_string());
        }
        let text = std::str::from_utf8(&self.bytes[start..self.pos]).map_err(|e| e.to_string())?;
        text.parse::<f64>()
            .map(Json::Num)
            .map_err(|e| e.to_string())
    }

    fn string(&mut self) -> Result<String, String> {
        self.expect(b'"')?;
        let mut out = String::new();
        loop {
            let byte = self.peek().ok_or("unterminated".to_string())?;
            self.pos += 1;
            match byte {
                b'"' => return Ok(out),
                b'\\' => {
                    let esc = self.peek().ok_or("bad escape".to_string())?;
                    self.pos += 1;
                    // Keep in lockstep with manifest::escape_json.
                    match esc {
                        b'"' | b'/' => out.push(esc as char),
                        b'\\' => out.push('\\'),
                        b'n' | b'r' | b't' => out.push(match esc {
                            b'n' => '\n',
                            b'r' => '\r',
                            _ => '\t',
                        }),
                        b'b' => out.push('\u{8}'),
                        b'f' => out.push('\u{c}'),
                        _ => return Err("bad escape".to_string()),
                    }
                }
                0x00..=0x1F => return Err("control char".to_string()),
                _ => out.push(byte as char),
            }
        }
    }

    fn object(&mut self) -> Result<Json, String> {
        self.expect(b'{')?;
        let mut pairs = Vec::new();
        self.ws();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            return Ok(Json::Obj(pairs));
        }
        loop {
            self.ws();
            if self.peek() != Some(b'"') {
                return Err("key must be string".to_string());
            }
            let key = self.string()?;
            self.ws();
            self.expect(b':')?;
            let value = self.value()?;
            pairs.push((key, value));
            self.ws();
            match self.peek() {
                Some(b',') => {
                    self.pos += 1;
                    self.ws();
                    if matches!(self.peek(), Some(b'}' | b']') | None) {
                        return Err("trailing comma".to_string());
                    }
                }
                Some(b'}') => {
                    self.pos += 1;
                    return Ok(Json::Obj(pairs));
                }
                Some(b']') => return Err("mismatched ]".to_string()),
                _ => return Err("expected , or }".to_string()),
            }
        }
    }

    fn array(&mut self) -> Result<Json, String> {
        self.expect(b'[')?;
        let mut items = Vec::new();
        self.ws();
        if self.peek() == Some(b']') {
            self.pos += 1;
            return Ok(Json::Arr(items));
        }
        loop {
            items.push(self.value()?);
            self.ws();
            match self.peek() {
                Some(b',') => {
                    self.pos += 1;
                    self.ws();
                    if matches!(self.peek(), Some(b']' | b'}') | None) {
                        return Err("trailing comma".to_string());
                    }
                }
                Some(b']') => {
                    self.pos += 1;
                    return Ok(Json::Arr(items));
                }
                Some(b'}') => return Err("mismatched }".to_string()),
                _ => return Err("expected , or ]".to_string()),
            }
        }
    }
}

fn unique_dir(tag: &str) -> PathBuf {
    let id = std::process::id();
    PathBuf::from(capture::ARTIFACT_ROOT).join(format!("test-{tag}-{id}"))
}

fn test_config(tag: &str, scenario: &str, settle: u64) -> runner::VisualConfig {
    let dir = unique_dir(tag);
    capture::prepare_current_dir(&dir).expect("prepare");
    runner::VisualConfig {
        screenshot_path: capture::screenshot_path(&dir, scenario),
        manifest_path: capture::manifest_path(&dir),
        scenario: scenario.to_string(),
        artifact_dir: dir,
        settle_frames: settle,
        keep_artifacts: false,
    }
}

fn exits_with(app: &App, success: bool) -> bool {
    let messages = app.world().resource::<Messages<AppExit>>();
    if success {
        messages
            .iter_current_update_messages()
            .any(|e| e.is_success())
    } else {
        messages
            .iter_current_update_messages()
            .any(|e| e.is_error())
    }
}

#[test]
fn observer_write_paths_cover_pass_and_fail() {
    for (tag, pass) in [("observer-pass", true), ("observer-fail", false)] {
        let config = test_config(tag, "initial", 2);
        let dir = config.artifact_dir.clone();
        // No seed: pass proves the sync handler writes inline.
        assert!(
            !config.screenshot_path.exists(),
            "capture starts without a file"
        );
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.insert_resource(config.clone());
        app.insert_resource(runner::VisualFrames::default());
        app.add_observer(runner::on_visual_screenshot);
        let entity = app.world_mut().spawn_empty().id();
        let image = if pass {
            Image::default()
        } else {
            Image::default_uninit()
        };
        app.world_mut()
            .trigger(ScreenshotCaptured { entity, image });
        if pass {
            assert!(app.world().resource::<runner::VisualFrames>().done);
            assert!(!dir.exists(), "pass cleans");
            assert!(exits_with(&app, true));
        } else {
            let text = std::fs::read_to_string(&config.manifest_path).expect("manifest");
            assert!(text.contains("\"status\": \"fail\""));
            assert!(dir.exists(), "fail preserves");
            assert!(exits_with(&app, false));
            capture::cleanup_on_success(&dir).expect("cleanup");
        }
    }
}

#[test]
fn manifest_shape_parses_with_escapes_and_top_level_cells() {
    let config = test_config("shape", "date-open", 2);
    let dir = config.artifact_dir.clone();
    let tricky = "quote \" back\\slash\nnewline\rCR\tTAB\u{8}BS\u{c}FF".to_string();
    let rich = manifest::RichManifest {
        scenario: driver::Scenario::DateOpen.as_str().to_string(),
        viewport_logical: [1280, 860],
        viewport_physical: [2560, 1720],
        window_scale_factor: Some(2.0),
        ui_scale: Some(1.0),
        image_size: [2560, 1720],
        screenshot_file: "date-open.png".to_string(),
        status: "pass".to_string(),
        message: tricky.clone(),
        entities: vec![manifest::EntityRecord {
            key: "date_trigger".to_string(),
            found: true,
            entity: Some(42),
            detail: "trip-date_trigger open=true".to_string(),
            logical: Some(manifest::LogicalBounds {
                x: 8.0,
                y: 12.0,
                width: 160.0,
                height: 32.0,
            }),
            physical: Some([320.0, 64.0]),
        }],
        date_cells: vec![
            manifest::DateCellRecord {
                cell: 0,
                name: "trip-date_day_0".to_string(),
                found: true,
                logical: None,
            },
            manifest::DateCellRecord {
                cell: 1,
                name: "trip-date_day_1".to_string(),
                found: true,
                logical: None,
            },
        ],
    };
    let path = manifest::write_rich_manifest(&dir, &rich).expect("write");
    let text = std::fs::read_to_string(&path).expect("read");
    let root = parse_json(&text).expect("manifest parses");
    assert_eq!(
        root.get("scenario").and_then(|v| v.as_str()),
        Some("date-open")
    );
    let viewport = root.get("viewport").expect("viewport");
    let logical = viewport.get("logical").expect("logical");
    assert_eq!(logical.get("width").and_then(|v| v.as_f64()), Some(1280.0));
    let physical = viewport.get("physical").expect("physical");
    assert_eq!(
        physical.get("height").and_then(|v| v.as_f64()),
        Some(1720.0)
    );
    assert_eq!(
        root.get("window_scale_factor").and_then(|v| v.as_f64()),
        Some(2.0)
    );
    let entities = root.get("entities").expect("entities");
    let trigger = entities.get("date_trigger").expect("trigger");
    assert!(matches!(trigger.get("found"), Some(Json::Bool(true))));
    let width = trigger
        .get("bounds_logical")
        .and_then(|v| v.get("width"))
        .and_then(|v| v.as_f64())
        .unwrap_or(0.0);
    assert!((width - 160.0).abs() < 0.01, "numeric bounds");
    let cells = root
        .get("date_cells")
        .and_then(|v| v.as_arr())
        .expect("cells array");
    assert_eq!(cells.len(), 2, "array length");
    assert_eq!(
        cells[0].get("name").and_then(|v| v.as_str()),
        Some("trip-date_day_0")
    );
    assert_eq!(
        root.get("message").and_then(|v| v.as_str()),
        Some(tricky.as_str())
    );
    for bad in ["{]", "{\"a\":1,}", "[1,2,]"] {
        assert!(parse_json(bad).is_err(), "reject {bad}");
    }
    capture::cleanup_on_success(&dir).expect("cleanup");
    assert!(!dir.exists());
}
