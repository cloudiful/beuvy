/// TypeScript-facing type of a UI field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UiType {
    /// Unsafe `any`.
    Any,
    /// `string`.
    String,
    /// `boolean`.
    Boolean,
    /// `number`.
    Number,
    /// A reference to a game-provided named type.
    Named(String),
    /// An inline string literal union, e.g. `"a" | "b"`.
    LiteralUnion(Vec<String>),
    /// An optional value.
    Optional(Box<UiType>),
    /// An array of values.
    Array(Box<UiType>),
    /// An inline object with named fields.
    Object(Vec<UiField>),
}

/// A named field with its UI type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UiField {
    pub name: String,
    pub ty: UiType,
}

/// A dispatchable UI action exposed to the frontend.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UiActionSpec {
    pub id: String,
    pub domain: String,
    pub ts_name: String,
    pub params: Vec<UiField>,
}

/// A page and the props interface its SFC receives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UiPageSpec {
    pub interface_name: String,
    pub asset_path: String,
    pub props: UiType,
}

/// The complete UI surface a game exposes to the generator.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct UiSchema {
    pub actions: Vec<UiActionSpec>,
    pub pages: Vec<UiPageSpec>,
}
