use super::{Element, Error};

#[derive(Default)]
pub(super) struct Markup {
    stack: Vec<Element>,
    size: usize,
}

impl Markup {
    pub(super) fn reserve(&mut self, size: usize) -> Result<(), Error> {
        self.size = self.size.saturating_add(size);
        if self.size > super::MAX_TSX_BYTES {
            return Err(Error::InvalidDsl("oversized TSX template".into()));
        }
        Ok(())
    }

    pub(super) fn open(&mut self, tag: &str, offset: u32) -> Result<(), Error> {
        if self.stack.len() >= 128 {
            return Err(Error::InvalidDsl(format!(
                "TSX byte {offset}: template too deeply nested"
            )));
        }
        self.reserve(tag.len() + std::mem::size_of::<Element>())?;
        self.stack.push(Element {
            tag: tag.to_owned(),
            offset,
            ..Default::default()
        });
        Ok(())
    }

    pub(super) fn attr(&mut self, key: &str, value: String) -> Result<(), Error> {
        self.reserve(key.len() + value.len() + std::mem::size_of::<(String, String)>())?;
        self.stack
            .last_mut()
            .unwrap()
            .attrs
            .push((key.to_owned(), value));
        Ok(())
    }

    pub(super) fn text(&mut self, value: &str) -> Result<(), Error> {
        self.reserve(value.len())?;
        if let Some(last) = self.stack.last_mut().unwrap().children.last_mut()
            && last.tag.is_empty()
        {
            last.text.push_str(value);
        } else {
            self.reserve(std::mem::size_of::<Element>())?;
            let parent = self.stack.last_mut().unwrap();
            parent.children.push(Element {
                text: value.to_owned(),
                offset: parent.offset,
                ..Default::default()
            });
        }
        Ok(())
    }

    pub(super) fn close(&mut self) {
        if self.stack.len() > 1 {
            let child = self.stack.pop().unwrap();
            self.stack.last_mut().unwrap().children.push(child);
        }
    }

    pub(super) fn root(&self) -> &Element {
        &self.stack[0]
    }
}
