//! The only thing the server and the viewer share.

pub mod validate;

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// What the server returns for every request.
#[derive(Debug, Serialize, Deserialize)]
pub struct Page {
    /// Where the program is mounted, for example "/cgi-bin/ui". `action`
    /// paths are relative to it, so any page URL can be typed into the viewer.
    #[serde(default)]
    pub root: String,
    pub title: String,
    pub subtitle: String,
    pub nav: Vec<NavItem>,
    pub content: Vec<Node>,
    /// The company's style sheet. Empty means the viewer's theme.
    #[serde(default)]
    pub styles: Styles,
    /// Shown once as a notification when the page arrives.
    #[serde(default)]
    pub notification: Option<String>,
}

/// The light look, plus an optional dark one.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Styles {
    #[serde(flatten)]
    pub light: Sheet,
    #[serde(default)]
    pub dark: Option<Sheet>,
}

/// Styles by element type, like CSS tag selectors.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Sheet {
    pub page: Style,
    pub card: Style,
    pub stat: Style,
    /// Its background is the accent colour: switches and sliders use it too.
    pub button: Style,
    pub chart: ChartStyle,
    /// Where each sidebar item's icon and label sit within the full-width
    /// button, since the button itself is always as wide as the sidebar.
    pub nav_align: Align,
}

/// A flexbox-style alignment, independent of reading direction.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Align {
    #[default]
    Start,
    Center,
    End,
}

/// Colours are "#RRGGBB" or "#RRGGBBAA".
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Style {
    pub background: Option<String>,
    pub text: Option<String>,
    pub border: Option<String>,
    pub radius: Option<f32>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ChartStyle {
    pub colors: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct NavItem {
    pub label: String,
    pub icon: Icon,
    pub path: String,
    pub active: bool,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Icon {
    Dashboard,
    Cpu,
    Settings,
    Bell,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tone {
    Success,
    Warning,
    Neutral,
    Accent,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Tag {
    pub label: String,
    pub tone: Tone,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Point {
    pub label: String,
    pub value: f64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TabPage {
    pub label: String,
    pub children: Vec<Node>,
}

/// Every control has an `id`. The shell uses it to keep what the user entered,
/// and sends it back under that name when a `Submit` button is clicked.
#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Node {
    Column { children: Vec<Node> },
    /// Children sit side by side and wrap when there is no room.
    Row { children: Vec<Node> },
    /// A label on the left and one control on the right.
    Field { label: String, child: Box<Node> },
    Card { title: String, children: Vec<Node> },
    Stat { label: String, value: String },
    Text { value: String, #[serde(default)] muted: bool },
    /// Loads another page from a path on the same server.
    Button { label: String, action: String },
    /// Posts the value of every control to `action`.
    Submit { label: String, action: String },
    IconButton { icon: Icon, count: usize, tooltip: String },
    Input {
        id: String,
        placeholder: String,
        value: String,
        /// Renders as a password field (dots, with a reveal toggle).
        #[serde(default)]
        masked: bool,
    },
    Select { id: String, options: Vec<String>, selected: usize },
    Switch { id: String, value: bool },
    Checkbox { id: String, label: String, value: bool },
    Slider { id: String, min: f32, max: f32, value: f32 },
    /// Follows the slider named in `bind`, otherwise shows `value`.
    Progress { bind: Option<String>, value: f32 },
    /// `value` is "YYYY-MM-DD", or empty for no date.
    Date { id: String, value: String },
    Tabs { id: String, tabs: Vec<TabPage> },
    Avatars { names: Vec<String> },
    Tags { items: Vec<Tag> },
    BarChart { name: String, points: Vec<Point> },
    PieChart { points: Vec<Point> },
    /// Read-only, one page of rows. Each row has one cell per column.
    /// Turning the page requests `path?page=N`.
    DataTable {
        id: String,
        columns: Vec<TableColumn>,
        rows: Vec<Vec<String>>,
        page: usize,
        pages: usize,
        total: usize,
        path: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableColumn {
    pub title: String,
    pub width: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Value {
    Bool(bool),
    Number(f32),
    Text(String),
}

/// The body of a `Submit`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Submission {
    pub values: BTreeMap<String, Value>,
}
