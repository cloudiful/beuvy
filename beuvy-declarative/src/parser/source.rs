#[derive(Clone, Copy)]
pub(crate) enum SourceNode<'a> {
    #[cfg(any(feature = "vue", test))]
    Vue(roxmltree::Node<'a, 'a>, &'a crate::NativeRegistry),
    #[cfg(feature = "react")]
    Tsx(&'a Element, &'a crate::NativeRegistry),
}

#[cfg(feature = "react")]
#[derive(Default)]
pub(crate) struct Element {
    pub(super) tag: String,
    pub(super) attrs: Vec<(String, String)>,
    pub(super) children: Vec<Element>,
    pub(super) text: String,
    pub(super) offset: u32,
}

impl<'a> SourceNode<'a> {
    pub(crate) fn tag(self) -> &'a str {
        match self {
            #[cfg(any(feature = "vue", test))]
            Self::Vue(node, _) => node.tag_name().name(),
            #[cfg(feature = "react")]
            Self::Tsx(node, _) => &node.tag,
        }
    }

    pub(crate) fn has_tag_name(self, tag: &str) -> bool {
        self.tag() == tag
    }

    pub(crate) fn is_element(self) -> bool {
        !self.tag().is_empty()
    }

    pub(super) fn is_root(self) -> bool {
        match self {
            #[cfg(any(feature = "vue", test))]
            Self::Vue(node, _) => node == node.document().root_element(),
            #[cfg(feature = "react")]
            Self::Tsx(..) => false,
        }
    }

    pub(super) fn location(self) -> String {
        match self {
            #[cfg(any(feature = "vue", test))]
            Self::Vue(node, _) => {
                let pos = node.document().text_pos_at(node.range().start);
                format!("{}:{}", pos.row, pos.col)
            }
            #[cfg(feature = "react")]
            Self::Tsx(node, _) => format!("TSX byte {}", node.offset),
        }
    }

    pub(crate) fn text(self) -> Option<&'a str> {
        match self {
            #[cfg(any(feature = "vue", test))]
            Self::Vue(node, _) => node.text(),
            #[cfg(feature = "react")]
            Self::Tsx(node, _) => node.tag.is_empty().then_some(&node.text),
        }
    }

    pub(crate) fn attribute(self, key: &str) -> Option<&'a str> {
        match self {
            #[cfg(any(feature = "vue", test))]
            Self::Vue(node, _) => node.attribute(key),
            #[cfg(feature = "react")]
            Self::Tsx(node, _) => node
                .attrs
                .iter()
                .find(|(k, _)| k == key)
                .map(|(_, v)| v.as_str()),
        }
    }

    pub(super) fn attributes(self) -> impl Iterator<Item = (&'a str, &'a str)> {
        let iter = std::iter::empty();
        #[cfg(any(feature = "vue", test))]
        let iter = iter.chain(
            self.vue()
                .into_iter()
                .flat_map(|node| node.attributes().map(|a| (a.name(), a.value()))),
        );
        #[cfg(feature = "react")]
        let iter = iter.chain(
            self.tsx()
                .into_iter()
                .flat_map(|node| node.attrs.iter().map(|(k, v)| (k.as_str(), v.as_str()))),
        );
        iter
    }

    pub(super) fn registry(self) -> &'a crate::NativeRegistry {
        match self {
            #[cfg(any(feature = "vue", test))]
            Self::Vue(_, registry) => registry,
            #[cfg(feature = "react")]
            Self::Tsx(_, registry) => registry,
        }
    }

    pub(super) fn children(self) -> impl Iterator<Item = Self> {
        let iter = std::iter::empty();
        #[cfg(any(feature = "vue", test))]
        let iter = iter.chain(self.vue().into_iter().flat_map(move |node| {
            node.children()
                .map(move |child| Self::Vue(child, self.registry()))
        }));
        #[cfg(feature = "react")]
        let iter = iter.chain(self.tsx().into_iter().flat_map(move |node| {
            node.children
                .iter()
                .map(move |child| Self::Tsx(child, self.registry()))
        }));
        iter
    }

    #[cfg(any(feature = "vue", test))]
    fn vue(self) -> Option<roxmltree::Node<'a, 'a>> {
        match self {
            Self::Vue(node, _) => Some(node),
            #[cfg(feature = "react")]
            Self::Tsx(..) => None,
        }
    }

    #[cfg(feature = "react")]
    fn tsx(self) -> Option<&'a Element> {
        match self {
            #[cfg(any(feature = "vue", test))]
            Self::Vue(..) => None,
            Self::Tsx(node, _) => Some(node),
        }
    }
}
