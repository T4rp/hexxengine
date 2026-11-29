use hexxengine::{
    game::GameContext,
    glam::{Vec2, Vec4},
    text::textbox::{HorizontalJustification, VerticalJustification},
    thunderdome::Index,
    ui::{Frame, TextLabel, UiDim, UiTree},
};

const COLOR_BG: Vec4 = Vec4::new(0.01, 0.01, 0.01, 1.0);
const COLOR_BG2: Vec4 = Vec4::new(0.05, 0.05, 0.05, 1.0);
const COLOR_TEXT: Vec4 = Vec4::new(0.9, 0.9, 0.9, 1.0);

pub struct LevelEditorUi {
    elements: Vec<Index>,
    add_part_button: Index,
}

impl LevelEditorUi {
    pub fn new(ctx: &mut UiTree) -> Self {
        let dock = ctx.add_element(Frame {
            color: COLOR_BG,
            anchor: Vec2::ZERO,
            position: UiDim::new(0.0, 0.0, 0.0, 0.0),
            visible: true,
            size: UiDim::new(0.0, 0.0, 500.0, 100.0),
        });

        ctx.parent(ctx.root, dock);

        let add_part_button = ctx.add_element(
            TextLabel::builder()
                .vertical_justification(VerticalJustification::Center)
                .horizontal_justification(HorizontalJustification::Left)
                .size(UiDim::new(0.0, 0.0, 100.0, 30.0))
                .color(COLOR_TEXT)
                .background_color(COLOR_BG2)
                .text("Add part".into())
                .font_height(18)
                .build(),
        );

        ctx.parent(dock, add_part_button);
        ctx.enable_events(add_part_button);

        Self {
            elements: vec![dock, add_part_button],
            add_part_button,
        }
    }

    pub fn update(&mut self, game_ctx: &mut GameContext) {
        let button = game_ctx.ui_tree.get_element(self.add_part_button).unwrap();

        if button.pressed() {
            println!("Add part button pressed");
        }
    }
}
