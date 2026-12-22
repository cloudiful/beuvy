//! Shared helpers for the integration tests.
//!
//! `beuvy-codegen` is deliberately dependency-free, so tests parse the JSON
//! they assert on with the small self-contained parser below instead of adding
//! a third-party crate (which would also touch the workspace lockfile).

#![allow(dead_code)]

use std::collections::BTreeMap;
use std::path::PathBuf;

use beuvy_codegen::{
    GeneratorConfig, ToolchainVersions, UiActionSpec, UiField, UiPageSpec, UiSchema, UiType,
    UiWorkspaceMode,
};

/// A parsed JSON value.
#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<Json>),
    Object(BTreeMap<String, Json>),
}

impl Json {
    /// Returns the value for `key`, panicking when it is missing or not an object.
    pub fn get(&self, key: &str) -> &Json {
        match self {
            Json::Object(fields) => fields
                .get(key)
                .unwrap_or_else(|| panic!("missing JSON key `{key}`")),
            other => panic!("expected JSON object, got {other:?}"),
        }
    }

    /// Returns the string contents, panicking when this is not a JSON string.
    pub fn as_str(&self) -> &str {
        match self {
            Json::String(value) => value,
            other => panic!("expected JSON string, got {other:?}"),
        }
    }
}

/// Parses a complete JSON document.
pub fn parse(input: &str) -> Json {
    let mut parser = Parser { input, cursor: 0 };
    parser.skip_whitespace();
    let value = parser.parse_value();
    parser.skip_whitespace();
    assert_eq!(parser.cursor, parser.input.len(), "trailing JSON content");
    value
}

struct Parser<'a> {
    input: &'a str,
    cursor: usize,
}

impl Parser<'_> {
    fn peek(&self) -> Option<char> {
        self.input[self.cursor..].chars().next()
    }

    fn bump(&mut self) -> Option<char> {
        let character = self.peek()?;
        self.cursor += character.len_utf8();
        Some(character)
    }

    fn skip_whitespace(&mut self) {
        while matches!(self.peek(), Some(' ' | '\t' | '\n' | '\r')) {
            self.bump();
        }
    }

    fn expect(&mut self, expected: char) {
        match self.bump() {
            Some(actual) if actual == expected => {}
            other => panic!("expected `{expected}`, got {other:?} at {}", self.cursor),
        }
    }

    fn parse_value(&mut self) -> Json {
        match self.peek() {
            Some('{') => self.parse_object(),
            Some('[') => self.parse_array(),
            Some('"') => Json::String(self.parse_string()),
            Some('t') | Some('f') => self.parse_bool(),
            Some('n') => self.parse_null(),
            Some(character) if character == '-' || character.is_ascii_digit() => {
                self.parse_number()
            }
            other => panic!("unexpected JSON token {other:?} at {}", self.cursor),
        }
    }

    fn parse_object(&mut self) -> Json {
        self.expect('{');
        let mut fields = BTreeMap::new();
        self.skip_whitespace();
        if self.peek() == Some('}') {
            self.bump();
            return Json::Object(fields);
        }
        loop {
            self.skip_whitespace();
            let key = self.parse_string();
            self.skip_whitespace();
            self.expect(':');
            self.skip_whitespace();
            let value = self.parse_value();
            fields.insert(key, value);
            self.skip_whitespace();
            match self.bump() {
                Some(',') => {}
                Some('}') => return Json::Object(fields),
                other => panic!("unexpected token {other:?} in object at {}", self.cursor),
            }
        }
    }

    fn parse_array(&mut self) -> Json {
        self.expect('[');
        let mut items = Vec::new();
        self.skip_whitespace();
        if self.peek() == Some(']') {
            self.bump();
            return Json::Array(items);
        }
        loop {
            self.skip_whitespace();
            items.push(self.parse_value());
            self.skip_whitespace();
            match self.bump() {
                Some(',') => {}
                Some(']') => return Json::Array(items),
                other => panic!("unexpected token {other:?} in array at {}", self.cursor),
            }
        }
    }

    fn parse_string(&mut self) -> String {
        self.expect('"');
        let mut output = String::new();
        loop {
            match self.bump() {
                Some('"') => return output,
                Some('\\') => {
                    let escape = self.bump().expect("unterminated JSON escape");
                    match escape {
                        '"' => output.push('"'),
                        '\\' => output.push('\\'),
                        '/' => output.push('/'),
                        'b' => output.push('\u{08}'),
                        'f' => output.push('\u{0c}'),
                        'n' => output.push('\n'),
                        'r' => output.push('\r'),
                        't' => output.push('\t'),
                        'u' => output.push(self.parse_unicode_escape()),
                        other => panic!("unknown JSON escape `\\{other}`"),
                    }
                }
                Some(character) if character < ' ' => {
                    panic!("raw control character in JSON string at {}", self.cursor)
                }
                Some(character) => output.push(character),
                None => panic!("unterminated JSON string"),
            }
        }
    }

    /// Decodes one RFC 8259 `\uXXXX` escape into a Unicode scalar, combining a
    /// high/low surrogate pair into a single supplementary-plane character.
    fn parse_unicode_escape(&mut self) -> char {
        let code = self.parse_unicode_code_unit();
        if (0xD800..=0xDBFF).contains(&code) {
            let low = self.parse_low_surrogate();
            let scalar = 0x1_0000 + ((code - 0xD800) << 10) + (low - 0xDC00);
            char::from_u32(scalar).expect("surrogate pair must form a valid scalar")
        } else if (0xDC00..=0xDFFF).contains(&code) {
            panic!("lone low surrogate `\\u{code:04X}` in JSON string");
        } else {
            char::from_u32(code).expect("valid unicode scalar")
        }
    }

    fn parse_unicode_code_unit(&mut self) -> u32 {
        let mut code = 0u32;
        for _ in 0..4 {
            let digit = self.bump().expect("short unicode escape");
            let value = digit.to_digit(16).expect("hex digit");
            code = code * 16 + value;
        }
        code
    }

    /// Consumes the low half of a surrogate pair after a high surrogate.
    fn parse_low_surrogate(&mut self) -> u32 {
        match self.bump() {
            Some('\\') => {}
            other => panic!(
                "lone high surrogate must be followed by a low surrogate escape, got {other:?} at {}",
                self.cursor
            ),
        }
        match self.bump() {
            Some('u') => {}
            other => panic!(
                "lone high surrogate must be followed by a low surrogate escape, got `\\{other:?}` at {}",
                self.cursor
            ),
        }
        let low = self.parse_unicode_code_unit();
        if !(0xDC00..=0xDFFF).contains(&low) {
            panic!("lone high surrogate must be followed by a low surrogate, got `\\u{low:04X}`");
        }
        low
    }

    fn parse_bool(&mut self) -> Json {
        if self.input[self.cursor..].starts_with("true") {
            self.cursor += 4;
            Json::Bool(true)
        } else if self.input[self.cursor..].starts_with("false") {
            self.cursor += 5;
            Json::Bool(false)
        } else {
            panic!("invalid JSON literal at {}", self.cursor);
        }
    }

    fn parse_null(&mut self) -> Json {
        assert!(
            self.input[self.cursor..].starts_with("null"),
            "invalid JSON literal at {}",
            self.cursor
        );
        self.cursor += 4;
        Json::Null
    }

    fn parse_number(&mut self) -> Json {
        let start = self.cursor;
        while matches!(
            self.peek(),
            Some(character)
                if character == '-'
                    || character == '+'
                    || character == '.'
                    || character == 'e'
                    || character == 'E'
                    || character.is_ascii_digit()
        ) {
            self.bump();
        }
        Json::Number(
            self.input[start..self.cursor]
                .parse()
                .expect("valid JSON number"),
        )
    }
}

/// Schema exercising nested `Optional` types in both an action and page props.
pub fn optional_type_schema() -> UiSchema {
    UiSchema {
        actions: vec![UiActionSpec {
            id: "demo.run".to_string(),
            domain: "Demo".to_string(),
            ts_name: "demoRun".to_string(),
            params: vec![
                UiField {
                    name: "maybe".to_string(),
                    ty: UiType::Optional(Box::new(UiType::Optional(Box::new(UiType::Number)))),
                },
                UiField {
                    name: "tags".to_string(),
                    ty: UiType::Optional(Box::new(UiType::Array(Box::new(UiType::String)))),
                },
            ],
        }],
        pages: vec![UiPageSpec {
            interface_name: "DemoPageProps".to_string(),
            asset_path: "ui/pages/demo.vue".to_string(),
            props: UiType::Object(vec![
                UiField {
                    name: "flag".to_string(),
                    ty: UiType::Optional(Box::new(UiType::Optional(Box::new(UiType::Boolean)))),
                },
                UiField {
                    name: "items".to_string(),
                    ty: UiType::Optional(Box::new(UiType::Array(Box::new(UiType::Object(vec![
                        UiField {
                            name: "text".to_string(),
                            ty: UiType::String,
                        },
                    ]))))),
                },
                UiField {
                    name: "settings".to_string(),
                    ty: UiType::Optional(Box::new(UiType::Object(vec![UiField {
                        name: "enabled".to_string(),
                        ty: UiType::Boolean,
                    }]))),
                },
                UiField {
                    name: "rows".to_string(),
                    ty: UiType::Array(Box::new(UiType::Optional(Box::new(UiType::Object(vec![
                        UiField {
                            name: "cell".to_string(),
                            ty: UiType::String,
                        },
                    ]))))),
                },
                UiField {
                    name: "nested".to_string(),
                    ty: UiType::Array(Box::new(UiType::Optional(Box::new(UiType::String)))),
                },
                UiField {
                    name: "union_optional".to_string(),
                    ty: UiType::Optional(Box::new(UiType::Array(Box::new(UiType::String)))),
                },
            ]),
        }],
    }
}

/// Full-mode config whose dynamic strings contain JSON metacharacters; the
/// `ui_root` shell-quotes into double quotes that must also be JSON-escaped.
pub fn escaping_config() -> GeneratorConfig {
    GeneratorConfig {
        ui_root: PathBuf::from("ui'root"),
        mode: UiWorkspaceMode::Full,
        generated_dir: PathBuf::from("ui'root/src/generated"),
        package_name: "weird\"pkg\\name\nline\ttab".to_string(),
        generate_command: "cargo \"run\" --bin gen\\erator".to_string(),
        toolchain: ToolchainVersions {
            vue: "^3.5.42\n\"vue\"".to_string(),
            compiler_sfc: "3.5\\42".to_string(),
            postcss: "8.5\n28".to_string(),
            tailwindcss: "4.3\t3".to_string(),
            typescript: "7.1\"2".to_string(),
            vue_ts_mapper: "0.2\\7".to_string(),
        },
    }
}

/// Asserts that a generated `package.json` parses and that every dynamic value
/// round-trips. Expectations match [`escaping_config`], whose `ui_root`
/// shell-quotes to the literal `'ui'"'"'root'` below.
pub fn assert_package_json_round_trips(package: &str, config: &GeneratorConfig) {
    let parsed = parse(package);
    assert_eq!(
        parsed.get("name").as_str(),
        config.package_name.as_str(),
        "package_name must round-trip through JSON"
    );

    let scripts = parsed.get("scripts");
    let command = config.generate_command.trim_end();
    let expected_script = |mode: &str| {
        format!(
            "{command} --mode {mode} --ui-root {ui_root}",
            ui_root = r#"'ui'"'"'root'"#
        )
    };
    assert_eq!(scripts.get("generate:ui").as_str(), expected_script("full"));
    assert_eq!(
        scripts.get("generate:ui:full").as_str(),
        expected_script("full")
    );
    assert_eq!(
        scripts.get("generate:ui:lite").as_str(),
        expected_script("lite")
    );

    let deps = parsed.get("devDependencies");
    for (key, expected) in [
        ("vue", &config.toolchain.vue),
        ("@vue/compiler-sfc", &config.toolchain.compiler_sfc),
        ("postcss", &config.toolchain.postcss),
        ("tailwindcss", &config.toolchain.tailwindcss),
        ("typescript", &config.toolchain.typescript),
        ("@chatium/vue-ts-mapper-rs", &config.toolchain.vue_ts_mapper),
    ] {
        assert_eq!(deps.get(key).as_str(), expected.as_str(), "key `{key}`");
    }
}
