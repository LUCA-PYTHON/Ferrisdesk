use eframe::egui;

#[derive(Clone, Copy, PartialEq)]
pub enum Pose {
    Idle = 0,
    Blink = 1,
    Wave = 2,
    Happy = 3,
    #[allow(dead_code)]
    Think = 4,
    Error = 5,
}

const FRAMES: [usize; 6] = [8; 6];
const COLUMNS: f32 = 8.0;
const ROWS: f32 = 6.0;
const FPS: f64 = 12.0;
const SIZE: f32 = 90.0;

pub struct Funki {
    texture: egui::TextureHandle,
    pose: Pose,
    since: f64,
    pub visible: bool,
    pub dodge: bool,
    rect: Option<egui::Rect>,
}

impl Funki {
    pub fn new(ctx: &egui::Context) -> Funki {
        let image = image::load_from_memory(include_bytes!("../../assets/funki.png"))
            .expect("funki.png is not a valid PNG")
            .to_rgba8();
        let size = [image.width() as usize, image.height() as usize];
        let pixels = egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw());
        let texture = ctx.load_texture("funki", pixels, egui::TextureOptions::LINEAR);
        Funki {
            texture,
            pose: Pose::Wave,
            since: 0.0,
            visible: true,
            dodge: false,
            rect: None,
        }
    }

    pub fn set(&mut self, pose: Pose, now: f64) {
        self.pose = pose;
        self.since = now;
    }

    pub fn update_pose(&mut self, now: f64) {
        let frames = FRAMES[self.pose as usize];
        let one_show = !matches!(self.pose, Pose::Idle | Pose::Think);

        if one_show && now - self.since >= frames as f64 / FPS {
            self.set(Pose::Idle, now);
        }
        if self.pose == Pose::Idle && now - self.since > 4.0 {
            self.set(Pose::Blink, now);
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
        let right = SIZE * 0.19;
        let down = SIZE * 0.17;
        let area = egui::Area::new(egui::Id::unique("funki"))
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
        self.update_pose(now);

        let row = self.pose as usize;
        let frame = ((now - self.since) * FPS) as usize % FRAMES[row];
        let uv = egui::Rect::from_min_size(
            egui::pos2(frame as f32 / COLUMNS, row as f32 / ROWS),
            egui::vec2(1.0 / COLUMNS, 1.0 / ROWS),
        );
        let fade =
            ui.ctx()
                .animate_bool_with_time(egui::Id::unique("funki_fade"), self.dodge, 0.25);
        let alpha = 1.0 - 0.8 * fade;

        let response = ui.add(
            egui::Image::new(&self.texture)
                .uv(uv)
                .tint(egui::Color32::from_white_alpha((alpha * 255.0) as u8))
                .fit_to_exact_size(egui::vec2(SIZE, SIZE))
                .sense(egui::Sense::click()),
        );
        if response.clicked() {
            self.set(Pose::Happy, now);
        }

        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis((1000.0 / FPS) as u64));
    }
}
