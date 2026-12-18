#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeComponentSpec {
    pub name: &'static str,
    pub props: &'static [NativeProp],
    pub events: &'static [&'static str],
    pub slots: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeProp {
    pub name: &'static str,
    pub kind: NativePropKind,
    pub required: bool,
    pub default: Option<&'static str>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativePropKind {
    Number,
    Boolean,
    String,
    Enum(&'static [&'static str]),
}

fn identifier(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_lowercase())
        && name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
}

impl NativePropKind {
    pub fn accepts_literal(self, raw: &str) -> bool {
        match self {
            Self::Number => raw.parse::<f64>().is_ok_and(f64::is_finite),
            Self::Boolean => matches!(raw, "true" | "false"),
            Self::String => true,
            Self::Enum(options) => options.contains(&raw),
        }
    }
}

impl NativeComponentSpec {
    pub fn validate(&self) -> Result<(), String> {
        if !self.name.starts_with(|c: char| c.is_ascii_uppercase())
            || !self.name.bytes().all(|c| c.is_ascii_alphanumeric())
        {
            return Err(format!(
                "expected PascalCase native component name: `{}`",
                self.name
            ));
        }
        for (kind, fields) in [("event", self.events), ("slot", self.slots)] {
            let mut seen = std::collections::BTreeSet::new();
            for field in fields {
                if !identifier(field) || !seen.insert(field) {
                    return Err(format!(
                        "invalid or duplicate {kind} `{}.{field}`",
                        self.name
                    ));
                }
            }
        }
        let mut names = std::collections::BTreeSet::new();
        for prop in self.props {
            let name = prop.name;
            if let NativePropKind::Enum(options) = prop.kind {
                let mut seen = std::collections::BTreeSet::new();
                if options.is_empty()
                    || options.iter().any(|value| {
                        value.is_empty()
                            || !value
                                .bytes()
                                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
                            || !seen.insert(value)
                    })
                {
                    return Err(format!("invalid enum `{}.{name}`", self.name));
                }
            }
            if let Some(value) = prop.default
                && (prop.required || !prop.kind.accepts_literal(value))
            {
                return Err(format!("invalid default `{}.{name}`", self.name));
            }
            if !identifier(name) {
                return Err(format!("invalid native prop `{}.{name}`", self.name));
            }
            let lower = name.to_ascii_lowercase();
            if lower.starts_with("on")
                || matches!(
                    lower.as_str(),
                    "class"
                        | "classname"
                        | "key"
                        | "ref"
                        | "ref_for"
                        | "ref_key"
                        | "children"
                        | "style"
                        | "slot"
                        | "slots"
                        | "is"
                        | "innerhtml"
                        | "textcontent"
                        | "dangerouslysetinnerhtml"
                        | "constructor"
                        | "prototype"
                )
            {
                return Err(format!("reserved native prop `{}.{name}`", self.name));
            }
            if !names.insert(name) {
                return Err(format!("duplicate native prop `{}.{name}`", self.name));
            }
        }
        Ok(())
    }

    pub fn prop(&self, name: &str) -> Option<&'static NativeProp> {
        self.props.iter().find(|prop| prop.name == name)
    }
}
