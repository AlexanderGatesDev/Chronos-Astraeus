use std::f32::consts::TAU;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use chrono::{Local, Timelike};
use eframe::egui::{self, Align2, Color32, FontId, Id, Pos2, Rect, Sense, Stroke, Vec2};
use serde::{Deserialize, Serialize};

const INK: Color32 = Color32::from_rgb(12, 17, 20);
const PAPER: Color32 = Color32::from_rgb(232, 241, 238);
const MUTED: Color32 = Color32::from_rgb(133, 153, 153);
const MINT: Color32 = Color32::from_rgb(164, 221, 201);
const AMBER: Color32 = Color32::from_rgb(237, 177, 113);
const DEFAULT_MOON_ORBIT_RATIO: f32 = 3.2;
const MAX_MOONS: u8 = 4;

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
enum ClockFace {
    #[default]
    Modern,
    Original,
}

#[derive(Clone, Copy)]
struct PlanetAppearance {
    radius: f32,
    color: Color32,
    orbit_distance: f32,
    moon_count: u8,
    moons: [MoonAppearance; MAX_MOONS as usize],
}

#[derive(Clone, Copy)]
struct MoonAppearance {
    radius: f32,
    color: Color32,
    orbit_ratio: f32,
    show_orbit_ring: bool,
    orbit_color: Color32,
    orbit_width: f32,
}

impl MoonAppearance {
    fn new(color: Color32, orbit_ratio: f32) -> Self {
        Self {
            radius: 1.5,
            color,
            orbit_ratio,
            show_orbit_ring: true,
            orbit_color: Color32::from_rgb(181, 211, 202),
            orbit_width: 0.8,
        }
    }
}

struct AppearanceSettings {
    planets: [PlanetAppearance; 6],
    show_orbit_rings: bool,
    orbit_color: Color32,
    orbit_width: f32,
    clock_orbit_distance: f32,
    clock_face: ClockFace,
}

impl Default for AppearanceSettings {
    fn default() -> Self {
        Self {
            planets: [
                PlanetAppearance {
                    radius: 4.0,
                    color: MINT,
                    orbit_distance: 0.39,
                    moon_count: 1,
                    moons: default_moons(AMBER),
                },
                PlanetAppearance {
                    radius: 3.0,
                    color: PAPER,
                    orbit_distance: 0.51,
                    moon_count: 0,
                    moons: default_moons(PAPER),
                },
                PlanetAppearance {
                    radius: 4.5,
                    color: AMBER,
                    orbit_distance: 0.63,
                    moon_count: 1,
                    moons: default_moons(MINT),
                },
                PlanetAppearance {
                    radius: 5.0,
                    color: MINT,
                    orbit_distance: 0.75,
                    moon_count: 0,
                    moons: default_moons(PAPER),
                },
                PlanetAppearance {
                    radius: 3.5,
                    color: PAPER,
                    orbit_distance: 0.87,
                    moon_count: 1,
                    moons: default_moons(PAPER),
                },
                PlanetAppearance {
                    radius: 3.0,
                    color: AMBER,
                    orbit_distance: 0.98,
                    moon_count: 0,
                    moons: default_moons(PAPER),
                },
            ],
            show_orbit_rings: true,
            orbit_color: Color32::from_rgb(181, 211, 202),
            orbit_width: 0.8,
            clock_orbit_distance: 0.27,
            clock_face: ClockFace::Modern,
        }
    }
}

fn default_moons(color: Color32) -> [MoonAppearance; MAX_MOONS as usize] {
    std::array::from_fn(|index| {
        MoonAppearance::new(color, DEFAULT_MOON_ORBIT_RATIO * (index as f32 + 1.0))
    })
}

#[derive(Deserialize, Serialize)]
struct SavedPlanetAppearance {
    radius: f32,
    color: [u8; 4],
    // Kept to migrate settings saved before moons became independently configurable.
    moon_color: [u8; 4],
    #[serde(default)]
    orbit_distance: Option<f32>,
    #[serde(default)]
    moon_count: Option<u8>,
    #[serde(default)]
    moon_orbit_ratio: Option<f32>,
    #[serde(default)]
    moons: Option<[SavedMoonAppearance; MAX_MOONS as usize]>,
}

#[derive(Deserialize, Serialize)]
struct SavedMoonAppearance {
    radius: f32,
    color: [u8; 4],
    orbit_ratio: f32,
    show_orbit_ring: bool,
    orbit_color: [u8; 4],
    orbit_width: f32,
}

#[derive(Deserialize, Serialize)]
struct SavedAppearanceSettings {
    planets: [SavedPlanetAppearance; 6],
    show_orbit_rings: bool,
    orbit_color: [u8; 4],
    #[serde(default = "default_orbit_width")]
    orbit_width: f32,
    #[serde(default = "default_clock_orbit_distance")]
    clock_orbit_distance: f32,
    #[serde(default)]
    clock_face: ClockFace,
}

fn default_orbit_width() -> f32 {
    0.8
}

fn default_clock_orbit_distance() -> f32 {
    0.27
}

struct Astraeus {
    started: Instant,
    appearance: AppearanceSettings,
    settings_open: bool,
    save_status: Option<String>,
    original_face: Option<OriginalFaceTextures>,
}

impl Default for Astraeus {
    fn default() -> Self {
        Self {
            started: Instant::now(),
            appearance: load_appearance().unwrap_or_default(),
            settings_open: false,
            save_status: None,
            original_face: None,
        }
    }
}

impl Astraeus {
    fn new(ctx: &egui::Context) -> Self {
        Self {
            original_face: OriginalFaceTextures::load(ctx),
            ..Self::default()
        }
    }
}

struct OriginalFaceTextures {
    hours: egui::TextureHandle,
    minutes: egui::TextureHandle,
    seconds: egui::TextureHandle,
}

impl OriginalFaceTextures {
    fn load(ctx: &egui::Context) -> Option<Self> {
        Some(Self {
            hours: load_texture(
                ctx,
                "original-hours",
                include_bytes!("../../../images/hours640sc.png"),
            )?,
            minutes: load_texture(
                ctx,
                "original-minutes",
                include_bytes!("../../../images/minutes640sc.png"),
            )?,
            seconds: load_texture(
                ctx,
                "original-seconds",
                include_bytes!("../../../images/nseconds640sc.png"),
            )?,
        })
    }
}

fn load_texture(ctx: &egui::Context, name: &str, bytes: &[u8]) -> Option<egui::TextureHandle> {
    let image = image::load_from_memory(bytes).ok()?.into_rgba8();
    let size = [image.width() as usize, image.height() as usize];
    let color_image = egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw());
    Some(ctx.load_texture(name, color_image, egui::TextureOptions::LINEAR))
}

impl eframe::App for Astraeus {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.request_repaint_after(Duration::from_millis(40));
        let mut settings_open = self.settings_open;

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                let painter = ui.painter_at(rect);
                let drag = ui.allocate_rect(rect, Sense::click_and_drag());
                if drag.drag_started() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                }

                let now = Local::now();
                let elapsed = self.started.elapsed().as_secs_f32();
                draw_widget(
                    &painter,
                    rect,
                    now,
                    elapsed,
                    &self.appearance,
                    self.original_face.as_ref(),
                );

                let settings_rect = Rect::from_min_size(
                    Pos2::new(rect.left() + 18.0, rect.top() + 15.0),
                    Vec2::new(76.0, 28.0),
                );
                if ui
                    .put(settings_rect, egui::Button::new("SETTINGS").frame(false))
                    .clicked()
                {
                    settings_open = !settings_open;
                }

                let close_rect = Rect::from_center_size(
                    Pos2::new(rect.right() - 28.0, rect.top() + 28.0),
                    Vec2::splat(28.0),
                );
                let close = ui.interact(close_rect, Id::new("close-widget"), Sense::click());
                painter.circle_filled(
                    close_rect.center(),
                    12.0,
                    if close.hovered() {
                        Color32::from_rgb(109, 61, 58)
                    } else {
                        Color32::from_rgba_unmultiplied(255, 255, 255, 18)
                    },
                );
                let cross = if close.hovered() { PAPER } else { MUTED };
                painter.line_segment(
                    [
                        close_rect.center() + Vec2::new(-3.0, -3.0),
                        close_rect.center() + Vec2::new(3.0, 3.0),
                    ],
                    Stroke::new(1.3_f32, cross),
                );
                painter.line_segment(
                    [
                        close_rect.center() + Vec2::new(3.0, -3.0),
                        close_rect.center() + Vec2::new(-3.0, 3.0),
                    ],
                    Stroke::new(1.3_f32, cross),
                );
                if close.clicked() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });

        if settings_open {
            let main_window = ctx.input(|input| input.viewport().outer_rect);
            let settings_position = main_window
                .map(|rect| rect.right_top() + Vec2::new(12.0, 0.0))
                .unwrap_or(Pos2::new(640.0, 80.0));
            settings_open = ctx.show_viewport_immediate(
                egui::ViewportId::from_hash_of("appearance-settings"),
                egui::ViewportBuilder::default()
                    .with_title("Chronos - Appearance")
                    .with_inner_size([520.0, 680.0])
                    .with_min_inner_size([520.0, 560.0])
                    .with_resizable(false)
                    .with_position(settings_position),
                |settings_ctx, _class| {
                    show_appearance_settings(
                        settings_ctx,
                        &mut self.appearance,
                        &mut self.save_status,
                    );
                    !settings_ctx.input(|input| input.viewport().close_requested())
                },
            );
        }
        self.settings_open = settings_open;
    }
}

fn show_appearance_settings(
    ctx: &egui::Context,
    appearance: &mut AppearanceSettings,
    save_status: &mut Option<String>,
) {
    egui::CentralPanel::default().show(ctx, |ui| {
        ui.heading("Appearance");
        egui::ComboBox::from_label("Clock face")
            .selected_text(match appearance.clock_face {
                ClockFace::Modern => "Modern",
                ClockFace::Original => "Original",
            })
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut appearance.clock_face, ClockFace::Modern, "Modern");
                ui.selectable_value(&mut appearance.clock_face, ClockFace::Original, "Original");
            });
        ui.checkbox(
            &mut appearance.show_orbit_rings,
            "Show planet and moon orbit rings",
        );
        ui.horizontal(|ui| {
            ui.label("Orbit ring color");
            ui.color_edit_button_srgba(&mut appearance.orbit_color)
                .on_hover_text("Change the color of all orbit rings");
        });
        ui.add(egui::Slider::new(&mut appearance.orbit_width, 0.5..=4.0).text("Ring width"));
        ui.add(
            egui::Slider::new(&mut appearance.clock_orbit_distance, 0.20..=0.40)
                .text("Clock face / hand planet orbit"),
        );
        ui.separator();

        egui::ScrollArea::vertical().show(ui, |ui| {
            for (index, planet) in appearance.planets.iter_mut().enumerate() {
                egui::CollapsingHeader::new(format!("Planet {}", index + 1))
                    .default_open(index == 0)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.add(egui::Slider::new(&mut planet.radius, 2.0..=14.0).text("Size"));
                            ui.color_edit_button_srgba(&mut planet.color)
                                .on_hover_text("Planet color");
                        });
                        ui.add(
                            egui::Slider::new(&mut planet.orbit_distance, 0.27..=0.98)
                                .text("Distance from sun"),
                        );
                        ui.add(
                            egui::Slider::new(&mut planet.moon_count, 0..=MAX_MOONS).text("Moons"),
                        );
                        for (moon_index, moon) in planet
                            .moons
                            .iter_mut()
                            .take(planet.moon_count as usize)
                            .enumerate()
                        {
                            egui::CollapsingHeader::new(format!("Moon {}", moon_index + 1)).show(
                                ui,
                                |ui| {
                                    ui.horizontal(|ui| {
                                        ui.add(
                                            egui::Slider::new(&mut moon.radius, 0.8..=6.0)
                                                .text("Size"),
                                        );
                                        ui.color_edit_button_srgba(&mut moon.color)
                                            .on_hover_text("Moon color");
                                    });
                                    ui.add(
                                        egui::Slider::new(&mut moon.orbit_ratio, 1.5..=20.0)
                                            .text("Orbit distance / planet size"),
                                    );
                                    ui.checkbox(&mut moon.show_orbit_ring, "Show this orbit ring");
                                    ui.horizontal(|ui| {
                                        ui.label("Ring color");
                                        ui.color_edit_button_srgba(&mut moon.orbit_color);
                                    });
                                    ui.add(
                                        egui::Slider::new(&mut moon.orbit_width, 0.4..=4.0)
                                            .text("Ring width"),
                                    );
                                },
                            );
                        }
                    });
            }
        });
        ui.separator();
        ui.horizontal(|ui| {
            if ui.button("Save settings").clicked() {
                *save_status = Some(match save_appearance(appearance) {
                    Ok(()) => "Settings saved".to_owned(),
                    Err(error) => format!("Save failed: {error}"),
                });
            }
            if let Some(status) = save_status {
                ui.label(status.as_str());
            }
        });
    });
}

impl From<&AppearanceSettings> for SavedAppearanceSettings {
    fn from(appearance: &AppearanceSettings) -> Self {
        Self {
            planets: std::array::from_fn(|index| {
                let planet = appearance.planets[index];
                SavedPlanetAppearance {
                    radius: planet.radius,
                    color: planet.color.to_srgba_unmultiplied(),
                    moon_color: planet.moons[0].color.to_srgba_unmultiplied(),
                    orbit_distance: Some(planet.orbit_distance),
                    moon_count: Some(planet.moon_count),
                    moon_orbit_ratio: Some(planet.moons[0].orbit_ratio),
                    moons: Some(planet.moons.map(Into::into)),
                }
            }),
            show_orbit_rings: appearance.show_orbit_rings,
            orbit_color: appearance.orbit_color.to_srgba_unmultiplied(),
            orbit_width: appearance.orbit_width,
            clock_orbit_distance: appearance.clock_orbit_distance,
            clock_face: appearance.clock_face,
        }
    }
}

impl From<SavedAppearanceSettings> for AppearanceSettings {
    fn from(saved: SavedAppearanceSettings) -> Self {
        let defaults = Self::default();
        let planets = saved
            .planets
            .into_iter()
            .zip(defaults.planets)
            .map(|(planet, default)| {
                let legacy_color = color_from_srgba(planet.moon_color);
                let legacy_ratio = planet
                    .moon_orbit_ratio
                    .unwrap_or(default.moons[0].orbit_ratio);
                let moon_count = planet
                    .moon_count
                    .unwrap_or(default.moon_count)
                    .min(MAX_MOONS);
                let moons = match planet.moons {
                    Some(moons) => moons.map(Into::into),
                    None => std::array::from_fn(|index| {
                        let mut moon = default.moons[index];
                        moon.color = legacy_color;
                        moon.orbit_ratio = legacy_ratio * (index as f32 + 1.0);
                        moon
                    }),
                };

                PlanetAppearance {
                    radius: planet.radius.clamp(2.0, 14.0),
                    color: color_from_srgba(planet.color),
                    orbit_distance: planet
                        .orbit_distance
                        .unwrap_or(default.orbit_distance)
                        .clamp(0.27, 0.98),
                    moon_count,
                    moons,
                }
            })
            .collect::<Vec<_>>()
            .try_into()
            .unwrap_or_else(|_| unreachable!());

        Self {
            planets,
            show_orbit_rings: saved.show_orbit_rings,
            orbit_color: Color32::from_rgba_unmultiplied(
                saved.orbit_color[0],
                saved.orbit_color[1],
                saved.orbit_color[2],
                saved.orbit_color[3],
            ),
            orbit_width: saved.orbit_width.clamp(0.5, 4.0),
            clock_orbit_distance: saved.clock_orbit_distance.clamp(0.25, 0.40),
            clock_face: saved.clock_face,
        }
    }
}

impl From<MoonAppearance> for SavedMoonAppearance {
    fn from(moon: MoonAppearance) -> Self {
        Self {
            radius: moon.radius,
            color: moon.color.to_srgba_unmultiplied(),
            orbit_ratio: moon.orbit_ratio,
            show_orbit_ring: moon.show_orbit_ring,
            orbit_color: moon.orbit_color.to_srgba_unmultiplied(),
            orbit_width: moon.orbit_width,
        }
    }
}

impl From<SavedMoonAppearance> for MoonAppearance {
    fn from(saved: SavedMoonAppearance) -> Self {
        Self {
            radius: saved.radius.clamp(0.8, 6.0),
            color: color_from_srgba(saved.color),
            orbit_ratio: saved.orbit_ratio.clamp(1.5, 20.0),
            show_orbit_ring: saved.show_orbit_ring,
            orbit_color: color_from_srgba(saved.orbit_color),
            orbit_width: saved.orbit_width.clamp(0.4, 4.0),
        }
    }
}

fn color_from_srgba(color: [u8; 4]) -> Color32 {
    Color32::from_rgba_unmultiplied(color[0], color[1], color[2], color[3])
}

fn settings_path() -> Option<PathBuf> {
    let home = std::env::var_os("HOME")?;
    Some(
        PathBuf::from(home)
            .join("Library/Application Support/Chronos-Astraeus")
            .join("settings.json"),
    )
}

fn load_appearance() -> Option<AppearanceSettings> {
    let contents = std::fs::read_to_string(settings_path()?).ok()?;
    let saved: SavedAppearanceSettings = serde_json::from_str(&contents).ok()?;
    Some(saved.into())
}

fn save_appearance(appearance: &AppearanceSettings) -> Result<(), String> {
    let path = settings_path().ok_or_else(|| "Could not locate the home directory".to_owned())?;
    let directory = path
        .parent()
        .ok_or_else(|| "Could not resolve the settings directory".to_owned())?;
    std::fs::create_dir_all(directory).map_err(|error| error.to_string())?;

    let contents = serde_json::to_vec_pretty(&SavedAppearanceSettings::from(appearance))
        .map_err(|error| error.to_string())?;
    let temporary_path = path.with_extension("tmp");
    std::fs::write(&temporary_path, contents).map_err(|error| error.to_string())?;
    std::fs::rename(temporary_path, path).map_err(|error| error.to_string())
}

fn draw_widget(
    painter: &egui::Painter,
    rect: Rect,
    now: chrono::DateTime<Local>,
    elapsed: f32,
    appearance: &AppearanceSettings,
    original_face: Option<&OriginalFaceTextures>,
) {
    let bounds = rect.shrink(5.0);
    let center = bounds.center();
    let radius = (bounds.width().min(bounds.height()) * 0.47).max(1.0);

    painter.rect_filled(
        bounds,
        28.0,
        Color32::from_rgba_unmultiplied(INK.r(), INK.g(), INK.b(), 238),
    );
    painter.rect_stroke(
        bounds,
        28.0,
        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(194, 221, 213, 30)),
        egui::StrokeKind::Inside,
    );

    let wash_center = center + Vec2::new(radius * 0.52, -radius * 0.55);
    for step in (1..=12).rev() {
        let fraction = step as f32 / 12.0;
        painter.circle_filled(
            wash_center,
            radius * 0.55 * fraction,
            Color32::from_rgba_unmultiplied(74, 128, 112, (2.0 + (1.0 - fraction) * 3.0) as u8),
        );
    }

    painter.text(
        Pos2::new(center.x, bounds.top() + 34.0),
        Align2::CENTER_CENTER,
        "A S T R A E U S",
        FontId::proportional(11.0),
        MUTED,
    );

    let hand_angles = clock_hand_angles(now.hour(), now.minute(), now.second(), now.nanosecond());
    let moon_angles = moon_tick_angles(now.hour(), now.minute(), now.second());
    draw_orbits(painter, center, radius, elapsed, moon_angles, appearance);
    match appearance.clock_face {
        ClockFace::Modern => draw_dial(painter, center, radius, now, hand_angles),
        ClockFace::Original => {
            if let Some(textures) = original_face {
                draw_original_face(painter, center, radius, now, hand_angles, textures);
            } else {
                draw_dial(painter, center, radius, now, hand_angles);
            }
        }
    }

    painter.text(
        Pos2::new(center.x, bounds.bottom() - 34.0),
        Align2::CENTER_CENTER,
        "LOCAL TIME",
        FontId::proportional(9.0),
        Color32::from_rgb(94, 117, 117),
    );
}

#[derive(Clone, Copy)]
struct ClockHandAngles {
    seconds: f32,
    minutes: f32,
    hours: f32,
}

fn clock_hand_angles(hour: u32, minute: u32, second: u32, nanosecond: u32) -> ClockHandAngles {
    let seconds = second as f32 + nanosecond as f32 / 1_000_000_000.0;
    let minutes = minute as f32 + seconds / 60.0;
    let hours = (hour % 12) as f32 + minutes / 60.0;

    ClockHandAngles {
        seconds: seconds * TAU / 60.0,
        minutes: minutes * TAU / 60.0,
        hours: hours * TAU / 12.0,
    }
}

fn moon_tick_angles(hour: u32, minute: u32, second: u32) -> ClockHandAngles {
    let seconds = second as f32;
    let minutes = minute as f32 + seconds / 60.0;
    let hours = (hour % 12) as f32 + minutes / 60.0;

    ClockHandAngles {
        seconds: seconds * TAU / 60.0,
        minutes: minutes * TAU / 60.0,
        hours: hours * TAU / 12.0,
    }
}

fn draw_orbits(
    painter: &egui::Painter,
    center: Pos2,
    radius: f32,
    elapsed: f32,
    moon_angles: ClockHandAngles,
    appearance: &AppearanceSettings,
) {
    if appearance.show_orbit_rings {
        painter.circle_stroke(
            center,
            radius * appearance.clock_orbit_distance,
            Stroke::new(
                appearance.orbit_width,
                orbit_ring_color(appearance.orbit_color, 24),
            ),
        );
        for (index, planet) in appearance.planets.iter().enumerate() {
            painter.circle_stroke(
                center,
                radius * planet.orbit_distance,
                Stroke::new(
                    appearance.orbit_width,
                    orbit_ring_color(appearance.orbit_color, if index % 2 == 0 { 31 } else { 20 }),
                ),
            );
        }
    }

    let bodies = [
        (16.0, moon_angles.seconds),
        (23.0, moon_angles.minutes),
        (31.0, moon_angles.hours),
        (74.0, moon_angles.seconds),
        (90.0, moon_angles.minutes),
        (50.0, moon_angles.hours),
    ];

    for (index, (period, moon_phase)) in bodies.iter().enumerate() {
        let planet = appearance.planets[index];
        let phase = elapsed * TAU / period + index as f32 * 0.83 - TAU * 0.25;
        let position =
            center + Vec2::new(phase.cos(), phase.sin()) * radius * planet.orbit_distance;
        painter.circle_filled(
            position,
            planet.radius + 3.0,
            Color32::from_rgba_unmultiplied(
                planet.color.r(),
                planet.color.g(),
                planet.color.b(),
                24,
            ),
        );
        painter.circle_filled(position, planet.radius, planet.color);

        for moon_index in 0..planet.moon_count {
            let moon = planet.moons[moon_index as usize];
            let orbit_radius = moon_orbit_radius(planet.radius, moon.orbit_ratio);
            let phase = *moon_phase + TAU * moon_index as f32 / planet.moon_count as f32;
            draw_moon(painter, position, orbit_radius, phase, moon, appearance);
        }
    }
}

fn orbit_ring_color(color: Color32, alpha: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha)
}

fn moon_orbit_radius(planet_radius: f32, ratio: f32) -> f32 {
    planet_radius * ratio
}

fn draw_moon(
    painter: &egui::Painter,
    planet: Pos2,
    orbit_radius: f32,
    phase: f32,
    moon: MoonAppearance,
    appearance: &AppearanceSettings,
) {
    if appearance.show_orbit_rings && moon.show_orbit_ring {
        painter.circle_stroke(
            planet,
            orbit_radius,
            Stroke::new(moon.orbit_width, orbit_ring_color(moon.orbit_color, 42)),
        );
    }
    let direction = Vec2::new(phase.sin(), -phase.cos());
    let position = planet + direction * orbit_radius;
    painter.circle_filled(
        position,
        moon.radius + 2.0,
        Color32::from_rgba_unmultiplied(moon.color.r(), moon.color.g(), moon.color.b(), 32),
    );
    painter.circle_filled(position, moon.radius, moon.color);
}

fn draw_original_face(
    painter: &egui::Painter,
    center: Pos2,
    radius: f32,
    now: chrono::DateTime<Local>,
    hand_angles: ClockHandAngles,
    textures: &OriginalFaceTextures,
) {
    let face_size = radius * 1.1;
    draw_rotated_texture(
        painter,
        &textures.minutes,
        center,
        face_size,
        hand_angles.minutes,
    );
    draw_rotated_texture(
        painter,
        &textures.hours,
        center,
        face_size,
        hand_angles.hours,
    );
    draw_rotated_texture(
        painter,
        &textures.seconds,
        center,
        face_size,
        hand_angles.seconds,
    );

    let clock = now.format("%I:%M").to_string();
    let clock = clock.strip_prefix('0').unwrap_or(&clock);
    painter.text(
        center + Vec2::new(0.0, -20.0),
        Align2::CENTER_CENTER,
        clock,
        FontId::proportional(27.0),
        PAPER,
    );
    painter.text(
        center + Vec2::new(0.0, 3.0),
        Align2::CENTER_CENTER,
        now.format("%m.%d.%y").to_string(),
        FontId::proportional(11.0),
        MINT,
    );
    painter.text(
        center + Vec2::new(0.0, 23.0),
        Align2::CENTER_CENTER,
        now.format("%A").to_string().to_uppercase(),
        FontId::proportional(10.0),
        MUTED,
    );
}

fn draw_rotated_texture(
    painter: &egui::Painter,
    texture: &egui::TextureHandle,
    center: Pos2,
    size: f32,
    angle: f32,
) {
    let half = size * 0.5;
    let offsets = [
        Vec2::new(-half, -half),
        Vec2::new(half, -half),
        Vec2::new(half, half),
        Vec2::new(-half, half),
    ];
    let uv = [
        Pos2::new(0.0, 0.0),
        Pos2::new(1.0, 0.0),
        Pos2::new(1.0, 1.0),
        Pos2::new(0.0, 1.0),
    ];
    let (sin, cos) = angle.sin_cos();
    let mut mesh = egui::Mesh::with_texture(texture.id());

    for (offset, uv) in offsets.into_iter().zip(uv) {
        let rotated = Vec2::new(
            offset.x * cos - offset.y * sin,
            offset.x * sin + offset.y * cos,
        );
        mesh.vertices.push(egui::epaint::Vertex {
            pos: center + rotated,
            uv,
            color: Color32::WHITE,
        });
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(egui::Shape::Mesh(mesh.into()));
}

fn draw_dial(
    painter: &egui::Painter,
    center: Pos2,
    radius: f32,
    now: chrono::DateTime<Local>,
    hand_angles: ClockHandAngles,
) {
    let dial_radius = radius * 0.235;
    painter.circle_filled(
        center,
        dial_radius + 9.0,
        Color32::from_rgba_unmultiplied(12, 17, 20, 232),
    );
    painter.circle_stroke(
        center,
        dial_radius + 9.0,
        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(193, 223, 211, 75)),
    );

    for tick in 0..60 {
        let angle = tick as f32 * TAU / 60.0 - TAU * 0.25;
        let major = tick % 5 == 0;
        let inner = dial_radius - if major { 11.0 } else { 5.0 };
        let outer = dial_radius - 1.0;
        let start = center + Vec2::new(angle.cos(), angle.sin()) * inner;
        let end = center + Vec2::new(angle.cos(), angle.sin()) * outer;
        painter.line_segment(
            [start, end],
            Stroke::new(
                if major { 1.6_f32 } else { 0.8_f32 },
                if major { PAPER } else { MUTED },
            ),
        );
    }

    draw_hand(
        painter,
        center,
        dial_radius * 0.54,
        hand_angles.hours,
        3.2,
        PAPER,
    );
    draw_hand(
        painter,
        center,
        dial_radius * 0.76,
        hand_angles.minutes,
        2.1,
        MINT,
    );
    draw_hand(
        painter,
        center,
        dial_radius * 0.88,
        hand_angles.seconds,
        1.0,
        AMBER,
    );
    painter.circle_filled(center, 3.2, AMBER);

    let clock = now.format("%I:%M").to_string();
    let clock = clock.strip_prefix('0').unwrap_or(&clock);
    painter.rect_filled(
        Rect::from_center_size(center + Vec2::new(0.0, 1.0), Vec2::new(119.0, 35.0)),
        6.0,
        Color32::from_rgba_unmultiplied(12, 17, 20, 241),
    );
    painter.text(
        center + Vec2::new(0.0, -1.0),
        Align2::CENTER_CENTER,
        clock,
        FontId::proportional(27.0),
        PAPER,
    );
    painter.text(
        center + Vec2::new(0.0, 25.0),
        Align2::CENTER_CENTER,
        now.format("%A  /  %b %d").to_string().to_uppercase(),
        FontId::proportional(8.5),
        MUTED,
    );
    painter.text(
        center + Vec2::new(0.0, -dial_radius - 20.0),
        Align2::CENTER_CENTER,
        now.format("%p").to_string(),
        FontId::proportional(9.0),
        MINT,
    );
}

fn draw_hand(
    painter: &egui::Painter,
    center: Pos2,
    length: f32,
    angle: f32,
    width: f32,
    color: Color32,
) {
    let direction = Vec2::new(angle.sin(), -angle.cos());
    let start = center - direction * length * 0.18;
    let end = center + direction * length;
    painter.line_segment([start, end], Stroke::new(width, color));
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Chronos - Astraeus")
            .with_inner_size([620.0, 620.0])
            .with_min_inner_size([440.0, 440.0])
            .with_transparent(true)
            .with_decorations(false)
            .with_always_on_top(),
        ..Default::default()
    };

    eframe::run_native(
        "Chronos - Astraeus",
        options,
        Box::new(|creation_context| Ok(Box::new(Astraeus::new(&creation_context.egui_ctx)))),
    )
}

#[cfg(test)]
mod tests {
    use super::{
        clock_hand_angles, moon_tick_angles, AppearanceSettings, Color32, SavedAppearanceSettings,
    };
    use std::f32::consts::TAU;

    #[test]
    fn clock_hand_angles_follow_their_periods() {
        let start = clock_hand_angles(0, 0, 0, 0);
        let after_one_second = clock_hand_angles(0, 0, 1, 0);

        assert!((after_one_second.seconds - start.seconds - TAU / 60.0).abs() < 1e-6);
        assert!((after_one_second.minutes - start.minutes - TAU / 3_600.0).abs() < 1e-6);
        assert!((after_one_second.hours - start.hours - TAU / 43_200.0).abs() < 1e-6);
    }

    #[test]
    fn moon_orbit_keeps_a_constant_planet_size_ratio() {
        let small_planet_orbit = super::moon_orbit_radius(3.0, 4.5);
        let large_planet_orbit = super::moon_orbit_radius(12.0, 4.5);
        let second_moon_orbit = super::moon_orbit_radius(3.0, 9.0);

        assert!((small_planet_orbit / 3.0 - 4.5).abs() < 1e-6);
        assert!((large_planet_orbit / 12.0 - 4.5).abs() < 1e-6);
        assert!((second_moon_orbit - small_planet_orbit * 2.0).abs() < 1e-6);
    }

    #[test]
    fn first_three_planets_have_independent_orbit_distances() {
        let mut appearance = AppearanceSettings::default();
        appearance.planets[0].orbit_distance = 0.31;
        appearance.planets[1].orbit_distance = 0.42;
        appearance.planets[2].orbit_distance = 0.57;

        assert_eq!(appearance.planets[0].orbit_distance, 0.31);
        assert_eq!(appearance.planets[1].orbit_distance, 0.42);
        assert_eq!(appearance.planets[2].orbit_distance, 0.57);
    }

    #[test]
    fn moon_angles_advance_in_discrete_second_ticks() {
        let current_tick = moon_tick_angles(3, 14, 20);
        let same_tick = moon_tick_angles(3, 14, 20);
        let next_tick = moon_tick_angles(3, 14, 21);

        assert_eq!(current_tick.seconds, same_tick.seconds);
        assert_eq!(current_tick.minutes, same_tick.minutes);
        assert_eq!(current_tick.hours, same_tick.hours);
        assert!((next_tick.seconds - current_tick.seconds - TAU / 60.0).abs() < 1e-6);
        assert!((next_tick.minutes - current_tick.minutes - TAU / 3_600.0).abs() < 1e-6);
        assert!((next_tick.hours - current_tick.hours - TAU / 43_200.0).abs() < 1e-6);
    }

    #[test]
    fn appearance_settings_round_trip_through_saved_format() {
        let mut appearance = AppearanceSettings::default();
        appearance.planets[0].color = Color32::from_rgba_unmultiplied(83, 141, 203, 127);
        appearance.planets[0].radius = 9.0;
        appearance.planets[0].orbit_distance = 0.30;
        appearance.planets[1].orbit_distance = 0.40;
        appearance.planets[2].orbit_distance = 0.60;
        appearance.planets[3].orbit_distance = 0.72;
        appearance.clock_orbit_distance = 0.32;
        appearance.planets[0].moon_count = 3;
        appearance.planets[0].moons[0].radius = 2.5;
        appearance.planets[0].moons[0].orbit_ratio = 5.0;
        appearance.planets[0].moons[0].show_orbit_ring = false;
        appearance.planets[0].moons[0].orbit_color = Color32::from_rgb(50, 180, 120);
        appearance.planets[0].moons[0].orbit_width = 1.7;
        appearance.planets[0].moons[1].orbit_ratio = 8.0;
        appearance.planets[0].moons[1].color = Color32::from_rgb(190, 90, 50);
        appearance.show_orbit_rings = false;
        appearance.orbit_width = 2.4;
        appearance.clock_face = super::ClockFace::Original;

        let serialized =
            serde_json::to_string(&SavedAppearanceSettings::from(&appearance)).unwrap();
        let saved: SavedAppearanceSettings = serde_json::from_str(&serialized).unwrap();
        let restored: AppearanceSettings = saved.into();

        assert_eq!(restored.planets[0].color, appearance.planets[0].color);
        assert_eq!(restored.planets[0].radius, appearance.planets[0].radius);
        assert_eq!(restored.planets[0].orbit_distance, 0.30);
        assert_eq!(restored.planets[1].orbit_distance, 0.40);
        assert_eq!(restored.planets[2].orbit_distance, 0.60);
        assert_eq!(restored.planets[3].orbit_distance, 0.72);
        assert_eq!(restored.planets[0].moon_count, 3);
        assert_eq!(restored.planets[0].moons[0].radius, 2.5);
        assert_eq!(restored.planets[0].moons[0].orbit_ratio, 5.0);
        assert!(!restored.planets[0].moons[0].show_orbit_ring);
        assert_eq!(
            restored.planets[0].moons[0].orbit_color,
            Color32::from_rgb(50, 180, 120)
        );
        assert_eq!(restored.planets[0].moons[0].orbit_width, 1.7);
        assert_eq!(restored.planets[0].moons[1].orbit_ratio, 8.0);
        assert_eq!(
            restored.planets[0].moons[1].color,
            Color32::from_rgb(190, 90, 50)
        );
        assert_eq!(restored.show_orbit_rings, appearance.show_orbit_rings);
        assert_eq!(restored.orbit_width, 2.4);
        assert_eq!(restored.clock_orbit_distance, 0.32);
        assert_eq!(restored.clock_face, super::ClockFace::Original);
    }

    #[test]
    fn older_settings_load_with_defaults_for_new_options() {
        let mut saved =
            serde_json::to_value(SavedAppearanceSettings::from(&AppearanceSettings::default()))
                .unwrap();
        let saved_object = saved.as_object_mut().unwrap();
        saved_object.remove("orbit_width");
        saved_object.remove("clock_orbit_distance");
        saved_object.remove("clock_face");
        for planet in saved_object["planets"].as_array_mut().unwrap() {
            let planet = planet.as_object_mut().unwrap();
            planet.remove("orbit_distance");
            planet.remove("moons");
        }

        let saved: SavedAppearanceSettings = serde_json::from_value(saved).unwrap();
        let restored: AppearanceSettings = saved.into();

        assert_eq!(restored.clock_face, super::ClockFace::Modern);
        assert_eq!(restored.orbit_width, 0.8);
        assert_eq!(restored.planets[0].orbit_distance, 0.39);
        assert_eq!(restored.clock_orbit_distance, 0.27);
        assert_eq!(restored.planets[0].moon_count, 1);
        assert_eq!(restored.planets[0].moons[0].orbit_ratio, 3.2);
        assert_eq!(restored.planets[1].moon_count, 0);
    }

    #[test]
    fn original_clock_assets_decode() {
        assert!(image::load_from_memory(include_bytes!("../../../images/hours640sc.png")).is_ok());
        assert!(
            image::load_from_memory(include_bytes!("../../../images/minutes640sc.png")).is_ok()
        );
        assert!(
            image::load_from_memory(include_bytes!("../../../images/nseconds640sc.png")).is_ok()
        );
    }
}
