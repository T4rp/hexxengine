use std::borrow::Cow;

use glam::{Vec2, Vec4};

use crate::{
    game::UNIFONT_FONT_HANDLE,
    text::{
        FontHandle, TextBox,
        textbox::{HorizontalJustification, VerticalJustification},
    },
    ui::{Element, UiDim, UiElement},
};

#[derive(Debug)]
pub struct TextLabel {
    pub(super) text_box: TextBox,
    pub(super) font: FontHandle,
    pub(super) font_height: u32,
    pub(super) horizontal_justification: HorizontalJustification,
    pub(super) vertical_justification: VerticalJustification,

    pub text: Cow<'static, str>,
    pub color: Vec4,
    pub background_color: Vec4,
    pub position: UiDim,
    pub size: UiDim,
    pub anchor: Vec2,
    pub visible: bool,
}

impl TextLabel {
    pub fn new(font: FontHandle) -> Self {
        let mut text_box = TextBox::new(font);
        text_box.set_horizontal_justification(HorizontalJustification::Center);
        text_box.set_vertical_justification(VerticalJustification::Center);
        text_box.set_font_height(14);

        Self {
            text_box: text_box,
            text: "".into(),
            font: font,
            color: Vec4::ZERO,
            position: UiDim::default(),
            size: UiDim::default(),
            anchor: Vec2::ZERO,
            font_height: 14,
            horizontal_justification: HorizontalJustification::Center,
            vertical_justification: VerticalJustification::Center,
            visible: true,
            background_color: Vec4::ZERO,
        }
    }

    pub fn builder() -> TextLabelBuilder {
        TextLabelBuilder::default()
    }

    pub fn set_font_height(&mut self, font_height: u32) {
        self.font_height = font_height;
        self.text_box.set_font_height(font_height);
    }

    pub fn set_text(&mut self, text: Cow<'static, str>) {
        self.text = text.clone();
        self.text_box.set_text(text.clone());
    }

    pub fn set_font(&mut self, font: FontHandle) {
        self.font = font;
        self.text_box.set_font(font);
    }

    pub fn set_horizontal_justification(
        &mut self,
        horizontal_justification: HorizontalJustification,
    ) {
        self.horizontal_justification = horizontal_justification;
        self.text_box
            .set_horizontal_justification(horizontal_justification);
    }

    pub fn set_vertical_justification(&mut self, vertical_justification: VerticalJustification) {
        self.vertical_justification = vertical_justification;
        self.text_box
            .set_vertical_justification(vertical_justification);
    }
}

impl UiElement for TextLabel {
    fn position(&self) -> UiDim {
        self.position
    }

    fn size(&self) -> UiDim {
        self.size
    }

    fn to_enum(self) -> Element {
        Element::TextLabel(self)
    }

    fn anchor(&self) -> Vec2 {
        self.anchor
    }

    fn visible(&self) -> bool {
        self.visible
    }
}

pub struct TextLabelBuilder {
    pub font: FontHandle,
    pub font_height: u32,
    pub horizontal_justification: HorizontalJustification,
    pub vertical_justification: VerticalJustification,
    pub text: Cow<'static, str>,
    pub color: Vec4,
    pub background_color: Vec4,
    pub position: UiDim,
    pub size: UiDim,
    pub anchor: Vec2,
    pub visible: bool,
}

impl TextLabelBuilder {
    pub fn new() -> Self {
        Self {
            font: UNIFONT_FONT_HANDLE,
            font_height: 18,
            horizontal_justification: HorizontalJustification::Center,
            vertical_justification: VerticalJustification::Center,
            text: "TextLabel".into(),
            color: Vec4::new(0.0, 0.0, 0.0, 1.0),
            background_color: Vec4::splat(1.0),
            position: UiDim::new(0.0, 0.0, 0.0, 0.0),
            size: UiDim::new(0.0, 0.0, 200.0, 50.0),
            anchor: Vec2::ZERO,
            visible: true,
        }
    }

    pub fn build(self) -> TextLabel {
        let mut text_label = TextLabel::new(self.font);
        text_label.set_font_height(self.font_height);
        text_label.set_horizontal_justification(self.horizontal_justification);
        text_label.set_vertical_justification(self.vertical_justification);
        text_label.set_text(self.text);
        text_label.color = self.color;
        text_label.background_color = self.background_color;
        text_label.position = self.position;
        text_label.size = self.size;
        text_label.anchor = self.anchor;
        text_label.visible = self.visible;
        text_label
    }

    pub fn font(mut self, font: FontHandle) -> Self {
        self.font = font;
        self
    }

    pub fn font_height(mut self, font_height: u32) -> Self {
        self.font_height = font_height;
        self
    }

    pub fn horizontal_justification(
        mut self,
        horizontal_justification: HorizontalJustification,
    ) -> Self {
        self.horizontal_justification = horizontal_justification;
        self
    }

    pub fn vertical_justification(mut self, vertical_justification: VerticalJustification) -> Self {
        self.vertical_justification = vertical_justification;
        self
    }

    pub fn text(mut self, text: Cow<'static, str>) -> Self {
        self.text = text;
        self
    }

    pub fn color(mut self, color: Vec4) -> Self {
        self.color = color;
        self
    }

    pub fn background_color(mut self, background_color: Vec4) -> Self {
        self.background_color = background_color;
        self
    }

    pub fn position(mut self, position: UiDim) -> Self {
        self.position = position;
        self
    }

    pub fn size(mut self, size: UiDim) -> Self {
        self.size = size;
        self
    }

    pub fn anchor(mut self, anchor: Vec2) -> Self {
        self.anchor = anchor;
        self
    }

    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }
}

impl Default for TextLabelBuilder {
    fn default() -> Self {
        Self::new()
    }
}
