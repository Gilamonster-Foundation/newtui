//! Layout vocabulary. The type of each control determines its legal attributes.

/// A stable host locator, independent of labels, child order and content.
/// Occurrence IDs are local to a particular instance.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Address {
    /// Instance in a single definition.
    pub node: String,
    /// A repeated item, if the target is inside an instance.
    pub occurrence: Option<String>,
}

impl Address {
    /// Target one instance.
    #[must_use]
    pub fn node(id: impl Into<String>) -> Self {
        Self {
            node: id.into(),
            occurrence: None,
        }
    }

    /// Qualify a target with a host occurrence key.
    #[must_use]
    pub fn occurrence(mut self, id: impl Into<String>) -> Self {
        self.occurrence = Some(id.into());
        self
    }
}

/// Exclusive regions of a vertical frame, in screen order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(
    feature = "layout-documents",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum Slot {
    /// A status or host banner.
    Header,
    /// Space left after reserving the other regions.
    Body,
    /// Optional accessory immediately before the footer.
    AboveInput,
    /// Bottom control, either an input or host-provided editor.
    Footer,
}

/// Banner behavior as content scrolls past its leading edge.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(
    feature = "layout-documents",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum Pin {
    /// Collapse to a status row at the top.
    #[default]
    OnReach,
    /// Leave with the scrolling content.
    Scroll,
}

/// Semantic presentation. The host chooses concrete colors and glyphs.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(
    feature = "layout-documents",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum Role {
    /// Use the host's default for the control.
    #[default]
    Normal,
    /// Status or progress.
    Status,
    /// Human-authored content.
    Human,
    /// Editor background.
    Input,
    /// Secondary information.
    Muted,
}

/// Presentation choices shared by lists of live and authored entries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "layout-documents", derive(serde::Serialize))]
pub struct Policy {
    /// Maximum share of available body height for each live spill, including its handle.
    pub window_percent: u8,
    /// Wrapped rows of authored text to preview. Zero requests all text.
    pub preview_rows: u16,
    /// Return the region to the frame while the bound source has no items.
    pub hide_when_empty: bool,
}

impl Policy {
    /// Rows below the handle, using a percentage of the granted body.
    /// At least one detail row fits beside a handle in two or more rows.
    #[must_use]
    pub fn detail_rows(self, body: usize) -> usize {
        let percent = usize::from(self.window_percent.min(100));
        let budget = (body / 100) * percent + (body % 100) * percent / 100;
        budget.max(2).min(body).saturating_sub(1)
    }
}

impl Default for Policy {
    fn default() -> Self {
        Self {
            window_percent: 40,
            preview_rows: 3,
            hide_when_empty: false,
        }
    }
}

/// Every supported control. A control can only refer to a named source.
/// Hosts bind interactive children without placing callbacks in the tree.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(
    feature = "layout-documents",
    derive(serde::Serialize),
    serde(tag = "kind", rename_all = "snake_case")
)]
pub enum Control {
    /// Ordered children. Each occupies a distinct slot.
    #[cfg_attr(
        feature = "layout-documents",
        serde(serialize_with = "super::documents::children")
    )]
    Frame(Vec<Node>),
    /// Full banner with an optional compact presentation.
    Status {
        /// Host status source.
        source: String,
        /// Behavior during overflow.
        pin: Pin,
    },
    /// Independent list of occurrences.
    Accordion {
        /// Host entries, which may be shared by other instances.
        source: String,
        /// Per-instance presentation choices.
        #[cfg_attr(feature = "layout-documents", serde(flatten))]
        policy: Policy,
    },
    /// An editor owned by the host.
    Input {
        /// Host editor binding.
        source: String,
        /// Optional flag which permits editing and submitting.
        #[cfg_attr(
            feature = "layout-documents",
            serde(skip_serializing_if = "Option::is_none")
        )]
        enabled: Option<String>,
        /// Maximum allocated height, including the first row.
        max_rows: u16,
    },
    /// A host-rendered child, for example a table.
    Host {
        /// Name declared by the host.
        source: String,
    },
}

impl Control {
    /// Return the data binding of a leaf.
    #[must_use]
    pub fn source(&self) -> Option<&str> {
        match self {
            Self::Frame(_) => None,
            Self::Status { source, .. }
            | Self::Accordion { source, .. }
            | Self::Input { source, .. }
            | Self::Host { source } => Some(source),
        }
    }
}

/// One instance. The same source can feed several distinct nodes.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "layout-documents", derive(serde::Serialize))]
pub struct Node {
    /// Unique across the tree, even inside a nested frame.
    pub id: String,
    /// Placement in the parent. Only the root has no slot.
    #[cfg_attr(
        feature = "layout-documents",
        serde(skip_serializing_if = "Option::is_none")
    )]
    pub slot: Option<Slot>,
    /// Optional presentation text, never an identifier.
    #[cfg_attr(
        feature = "layout-documents",
        serde(skip_serializing_if = "Option::is_none")
    )]
    pub label: Option<String>,
    /// Semantic role.
    pub role: Role,
    /// Optional boolean binding controlling visibility.
    #[cfg_attr(
        feature = "layout-documents",
        serde(skip_serializing_if = "Option::is_none")
    )]
    pub visible: Option<String>,
    /// Optional dialog definition. It takes no frame slot until the host opens it.
    #[cfg_attr(
        feature = "layout-documents",
        serde(skip_serializing_if = "Option::is_none")
    )]
    pub dialog: Option<Box<super::dialog::Spec>>,
    /// The component and its local policies.
    #[cfg_attr(feature = "layout-documents", serde(flatten))]
    pub control: Control,
}

impl Node {
    /// A standalone node or a child awaiting placement.
    #[must_use]
    pub fn new(id: &str, control: Control) -> Self {
        Self {
            id: id.into(),
            slot: None,
            label: None,
            visible: None,
            dialog: None,
            role: Role::Normal,
            control,
        }
    }

    /// A frame in declaration order.
    #[must_use]
    pub fn frame(id: &str, children: impl IntoIterator<Item = Self>) -> Self {
        Self::new(id, Control::Frame(children.into_iter().collect()))
    }

    /// A host status line.
    #[must_use]
    pub fn status(id: &str, source: &str, pin: Pin) -> Self {
        Self::new(
            id,
            Control::Status {
                source: source.into(),
                pin,
            },
        )
    }

    /// A live or static accordion.
    #[must_use]
    pub fn accordion(id: &str, source: &str, policy: Policy) -> Self {
        Self::new(
            id,
            Control::Accordion {
                source: source.into(),
                policy,
            },
        )
    }

    /// An editor enabled by default.
    #[must_use]
    pub fn input(id: &str, source: &str, max_rows: u16) -> Self {
        Self::new(
            id,
            Control::Input {
                source: source.into(),
                max_rows,
                enabled: None,
            },
        )
    }

    /// An input that accepts edits only when the host sets the named flag.
    #[must_use]
    pub fn gated_input(id: &str, source: &str, max_rows: u16, flag: &str) -> Self {
        Self::new(
            id,
            Control::Input {
                source: source.into(),
                max_rows,
                enabled: Some(flag.into()),
            },
        )
    }

    /// A child whose presentation and interaction belong to the host.
    #[must_use]
    pub fn host(id: &str, source: &str) -> Self {
        Self::new(
            id,
            Control::Host {
                source: source.into(),
            },
        )
    }

    /// Attach a declarative dialog to this node or its occurrences.
    #[must_use]
    pub fn with_dialog(mut self, spec: super::dialog::Spec) -> Self {
        self.dialog = Some(Box::new(spec));
        self
    }

    /// Place a child in a frame.
    #[must_use]
    pub fn at(mut self, slot: Slot) -> Self {
        self.slot = Some(slot);
        self
    }

    /// Set the displayed label.
    #[must_use]
    pub fn label(mut self, label: &str) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Select a semantic role.
    #[must_use]
    pub fn style(mut self, role: Role) -> Self {
        self.role = role;
        self
    }

    /// Show this instance only while the named host flag is set.
    #[must_use]
    pub fn visible_when(mut self, flag: &str) -> Self {
        self.visible = Some(flag.into());
        self
    }

    /// Target this instance, independent of its placement.
    #[must_use]
    pub fn address(&self) -> Address {
        Address::node(&self.id)
    }

    /// Children in declaration order. Leaves have none.
    #[must_use]
    pub fn children(&self) -> &[Self] {
        if let Control::Frame(children) = &self.control {
            children
        } else {
            &[]
        }
    }

    /// Find a direct child by placement.
    #[must_use]
    pub fn child(&self, slot: Slot) -> Option<&Self> {
        self.children()
            .iter()
            .find(|child| child.slot == Some(slot))
    }
}

/// A description without any live data or input effects.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "layout-documents", derive(serde::Serialize))]
pub struct Definition {
    /// Schema version. The current version is 1.
    pub version: u32,
    /// A frame or a standalone control.
    pub root: Node,
}

impl Definition {
    /// Start a version 1 layout.
    #[must_use]
    pub fn new(root: Node) -> Self {
        Self { version: 1, root }
    }
}
