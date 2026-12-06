use eframe::egui;
use ferrisdesk::firebu::{COLUMNS, Firebu, ROWS};

const SIZE: f32 = 90.0;
const WIDTH: f32 = 0.7;

pub struct FirebuView {
    texture: egui::TextureHandle,
    pub logic: Firebu,
    pub visible: bool,
    pub dodge: bool,
    rect: Option<egui::Rect>,
}

impl FirebuView {
    pub fn new(ctx: &egui::Context) -> FirebuView {
        let image = image::load_from_memory(include_bytes!("../../assets/firebu.png"))
            .expect("firebu.png is not a valid PNG")
            .to_rgba8();
        let size = [image.width() as usize, image.height() as usize];
        let pixels = egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw());
        let texture = ctx.load_texture("firebu", pixels, egui::TextureOptions::LINEAR);
        let now = ctx.input(|i| i.time);
        FirebuView {
            texture,
            logic: Firebu::new(now),
            visible: true,
            dodge: false,
            rect: None,
        }
    }

    pub fn dodged(&self, area: egui::Rect) -> bool {
        self.visible
            && self
                .rect
                .is_some_and(|r| r.shrink(SIZE * 0.15).intersects(area))
    }

    pub fn show_in_corner(&mut self, ctx: &egui::Context) {
        if !self.visible {
            return;
        }
        const DISTANCE: f32 = 4.0;
        let right = SIZE * WIDTH * 0.19;
        let down = SIZE * 0.17;
        let area = egui::Area::new(egui::Id::unique("firebu"))
            .anchor(
                egui::Align2::RIGHT_BOTTOM,
                [right - DISTANCE, down - DISTANCE],
            )
            .constrain(false)
            .order(egui::Order::Foreground)
            .show(ctx, |ui| self.draw(ui));

        self.rect = Some(area.response.rect);
    }

    fn draw(&mut self, ui: &mut egui::Ui) {
        let now = ui.input(|i| i.time);
        self.logic.update(now);

        let pose = self.logic.pose();
        let frame = self.logic.frame(now);
        let uv = egui::Rect::from_min_size(
            egui::pos2(
                frame as f32 / COLUMNS as f32,
                pose.row() as f32 / ROWS as f32,
            ),
            egui::vec2(1.0 / COLUMNS as f32, 1.0 / ROWS as f32),
        );
        let fade =
            ui.ctx()
                .animate_bool_with_time(egui::Id::unique("firebu_fade"), self.dodge, 0.25);
        let alpha = 1.0 - 0.8 * fade;

        let response = ui.add(
            egui::Image::new(&self.texture)
                .uv(uv)
                .tint(egui::Color32::from_white_alpha((alpha * 255.0) as u8))
                .fit_to_exact_size(egui::vec2(SIZE * WIDTH, SIZE))
                .sense(egui::Sense::click()),
        );
        if response.clicked() {
            self.logic.poke(now);
        }

        let wait = (1000.0 / pose.fps()) as u64;
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(wait));
    }
}
