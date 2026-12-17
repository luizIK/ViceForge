//! The window's frame: the side bar (the mark, the pages, the supporters) and the footer (the status and PLAY).

use super::*;

impl App {
    pub(super) fn toggle_card(&mut self, ui: &mut egui::Ui, key: &str, title: &str, note: &str, enabled: bool) {
        let (on, off) = (self.t("on"), self.t("off"));
        let mut v = self.s.on(key);
        card(ui, self.t(title), if note.is_empty() { "" } else { self.t(note) }, enabled, |ui| {
            if toggle(ui, &mut v, on, off) {}
        });
        self.s.set(key, if v { "on" } else { "off" });
    }

    pub(super) fn picker_card(&mut self, ui: &mut egui::Ui, key: &str, title: &str, note: &str, enabled: bool) -> bool {
        let (values, labels) = self.choices(key);
        let mut cur = self.s.get(key).to_owned();
        let mut changed = false;
        // Steps of one number (sensitivity, a budget, sharpening) are a slider.
        let steps = slider_steps(&values);
        let default_word = self.t("b_default");
        card(ui, self.t(title), if note.is_empty() { "" } else { self.t(note) }, enabled, |ui| {
            changed = match &steps {
                Some(steps) => step_slider(ui, &values, &labels, steps, &mut cur, default_word),
                None => picker(ui, key, &values, &labels, &mut cur, 250.0),
            };
        });
        if changed || !values.contains(&cur) {
            // An unknown value (an older one, a DLSS choice on another card) is the first.
            if !values.contains(&cur) && !values.is_empty() {
                cur = values[0].clone();
            }
            self.s.set(key, cur);
        }
        changed
    }

    /// The launcher's language, a row of the Support page.
    pub(super) fn language_row(&mut self, ui: &mut egui::Ui) {
        let mut lang_value = self.lang.code().to_owned();
        let langs: Vec<String> = Lang::ALL.iter().map(|l| l.code().to_owned()).collect();
        let names: Vec<String> = Lang::ALL.iter().map(|l| l.name().to_owned()).collect();
        let mut changed = false;
        card(ui, self.t("lang_title"), self.t("lang_tip"), true, |ui| {
            changed = picker(ui, "ui_language", &langs, &names, &mut lang_value, 220.0);
        });
        if changed {
            self.s.set("ui_language", lang_value.as_str());
            self.lang = App::lang_of(&lang_value);
            if matches!(self.lang, Lang::ZhCn | Lang::ZhTw) {
                fonts(ui.ctx(), true);
            }
            self.lang_arg = None;
        }
    }

    /// Compact active pipeline chips shown in the launch dock.
    fn dock_chips(&self) -> Vec<(String, bool)> {
        let mut chips = Vec::new();
        let res = match self.s.get("resolution") {
            "default" | "" => self.t("v_res_default").to_owned(),
            "monitor" => system::monitor_resolution(self.s.get("monitor")).unwrap_or_else(|| "Monitor".to_owned()),
            other => other.replace('x', "×"),
        };
        chips.push((res, false));
        let up = match self.s.get("upscaler") {
            "game taa" => "TAA".to_owned(),
            other => other
                .replace("fsr ", "FSR ")
                .replace("dlss ", "DLSS ")
                .replace("ultra performance", "Ultra Perf")
                .replace("ultra quality", "Ultra Qual")
                .replace("performance", "Perf")
                .replace("balanced", "Bal")
                .replace("quality", "Qual")
                .replace("native", "Native"),
        };
        chips.push((up, false));
        let fg = self.s.get("frame_generation");
        if fg != "off" && !fg.is_empty() {
            let fg_text = if let Some(n) = fg.strip_prefix("mvfg ") {
                format!("MVFG {} v7", n.replace('x', "×"))
            } else {
                fg.to_ascii_uppercase().replace('X', "×")
            };
            chips.push((fg_text, true));
        }
        if let Some(cap) = play::output_fps(self.s.get("output_fps")) {
            chips.push((format!("Cap {cap} FPS"), true));
        }
        chips
    }

    pub(super) fn top_bar(&mut self, ui: &mut egui::Ui) {
        let rect = ui.max_rect();
        let p = ui.painter();
        p.hline(rect.x_range(), rect.bottom() - 0.5, Stroke::new(1.0, c::LINE));

        // Left: ViceForge V emblem + wordmark + version pill.
        let mark = Rect::from_min_size(pos2(rect.left() + 18.0, rect.center().y - 14.0), vec2(28.0, 28.0));
        super::brand::paint_mark(p, mark);
        let title_r = paint_text(ui, pos2(mark.right() + 10.0, rect.center().y - 5.0), Align2::LEFT_CENTER, "VICEFORGE", cond(18.0), c::TEXT);
        let badge_text = format!("4.0  \u{00B7}  base {}", self.root.version);
        paint_text(ui, pos2(title_r.left() + 1.0, title_r.bottom() + 2.0), Align2::LEFT_TOP, &badge_text, FontId::new(pt(8.0), egui::FontFamily::Name("medium".into())), c::ACCENT);

        // Right: compact Discord button (keeps community link accessible without a sidebar).
        let discord_rect = Rect::from_min_size(pos2(rect.right() - 18.0 - 34.0, rect.center().y - 17.0), vec2(34.0, 34.0));
        let d_resp = ui.interact(discord_rect, ui.scope_id().with("discord_top"), Sense::click());
        let discord_blue = Color32::from_rgb(0x58, 0x65, 0xF2);
        if d_resp.hovered() {
            ui.painter().rect_filled(discord_rect, CornerRadius::same(8), c::NAV_HOVER);
        }
        ui.painter().rect_stroke(
            discord_rect,
            CornerRadius::same(8),
            Stroke::new(1.0, if d_resp.hovered() { discord_blue } else { c::CARD_LINE }),
            StrokeKind::Inside,
        );
        paint_text(ui, discord_rect.center(), Align2::CENTER_CENTER, "\u{E8F2}", icon(12.0), discord_blue);
        if d_resp.on_hover_text(self.t("discord_tip")).clicked() {
            paths::open(paths::DISCORD_URL);
        }

        // Center/Right: horizontal pill navigation tabs for the 5 pages.
        let nav_left = title_r.right().max(mark.right() + 128.0) + 18.0;
        let nav_right = discord_rect.left() - 14.0;
        let avail = (nav_right - nav_left).max(200.0);
        let tab_font_sel = FontId::new(pt(10.5), egui::FontFamily::Name("semibold".into()));
        let tab_font_off = FontId::new(pt(10.5), egui::FontFamily::Name("medium".into()));
        let tab_widths: Vec<f32> = PAGES
            .iter()
            .map(|(_, key, _)| {
                let lw = ui.fonts_mut(|f| f.layout_no_wrap(self.t(key).to_owned(), tab_font_sel.clone(), c::TEXT).size().x);
                (lw + 42.0).max(88.0)
            })
            .collect();
        let gap = 6.0;
        let sum_w: f32 = tab_widths.iter().sum::<f32>() + gap * (PAGES.len().saturating_sub(1)) as f32;
        let scale = if sum_w > avail { avail / sum_w } else { 1.0 };
        let used_w = sum_w * scale;
        let mut x = nav_left + ((avail - used_w) * 0.5).max(0.0);

        for (n, (_, key, glyph)) in PAGES.iter().enumerate() {
            let w = tab_widths[n] * scale;
            let r = Rect::from_min_size(pos2(x, rect.center().y - 19.0), vec2(w, 38.0));
            let resp = ui
                .interact(r, ui.scope_id().with(("nav", n)), Sense::click())
                .on_hover_text(fmt(self.t("nav_tip"), &[&format!("Ctrl+{}", n + 1)]));
            if resp.clicked() {
                self.page = n;
            }
            let sel = self.page == n;
            let painter = ui.painter();
            if sel {
                painter.rect_filled(r, CornerRadius::same(9), c::NAV_SEL);
                painter.rect_stroke(r, CornerRadius::same(9), Stroke::new(1.0, c::CHIP_LINE), StrokeKind::Inside);
                painter.rect_filled(
                    Rect::from_min_size(pos2(r.left() + 12.0, r.bottom() - 3.0), vec2((r.width() - 24.0).max(10.0), 3.0)),
                    CornerRadius::same(2),
                    c::ACCENT,
                );
            } else if resp.hovered() {
                painter.rect_filled(r, CornerRadius::same(9), c::NAV_HOVER);
            }
            if PAGES[n].0 == "support" && matches!(self.check, Check::New(_)) {
                painter.circle_filled(pos2(r.right() - 8.0, r.top() + 8.0), 3.5, c::CTA);
            }
            let font = if sel { tab_font_sel.clone() } else { tab_font_off.clone() };
            let label = self.t(key);
            let lw = ui.fonts_mut(|f| f.layout_no_wrap(label.to_owned(), font.clone(), c::TEXT).size().x);
            let content_w = 18.0 + lw;
            let cx = r.center().x - content_w * 0.5;
            paint_text(ui, pos2(cx + 6.0, r.center().y - 1.0), Align2::CENTER_CENTER, &glyph.to_string(), icon(11.0), if sel { c::ACCENT } else { c::SUB });
            paint_text(ui, pos2(cx + 18.0, r.center().y - 1.0), Align2::LEFT_CENTER, label, font, if sel || resp.hovered() { c::TEXT } else { c::NAV_TEXT });
            x += w + gap * scale;
        }
    }

    pub(super) fn footer(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, nav_w: f32) {
        let rect = ui.max_rect();
        ui.painter().hline(rect.x_range(), rect.top() + 0.5, Stroke::new(1.0, c::LINE));
        // While this folder's game runs, PLAY ends it instead (after a question).
        let ending = !self.running.1.is_empty();
        let play_label = if ending { self.t("end_game") } else { self.t("play") };
        let play_w = (ui.fonts_mut(|f| f.layout_no_wrap(play_label.to_owned(), cond(17.0), c::TEXT).size().x) + 92.0).max(184.0);
        let play_rect = Rect::from_min_size(pos2(rect.right() - 22.0 - play_w, rect.center().y - 23.0), vec2(play_w, 46.0));
        let enabled = self.root.layer.is_some() && self.task.is_none();
        let mut clicked = false;
        ui.scope_builder(egui::UiBuilder::new().max_rect(play_rect), |ui| {
            ui.add_enabled_ui(enabled, |ui| {
                let (r, resp) = ui.allocate_exact_size(vec2(play_w, 46.0), Sense::click());
                let on = ui.is_enabled();
                let fill = if !on {
                    c::OFF
                } else if ending {
                    if resp.is_pointer_button_down_on() {
                        c::FIELD_DOWN
                    } else if resp.hovered() {
                        c::FIELD_HOVER
                    } else {
                        c::FIELD
                    }
                } else if resp.is_pointer_button_down_on() {
                    c::CTA_DOWN
                } else if resp.hovered() {
                    c::CTA_HOVER
                } else {
                    c::CTA
                };
                ui.painter().rect_filled(r, CornerRadius::same(10), fill);
                if ending {
                    ui.painter().rect_stroke(r, CornerRadius::same(10), Stroke::new(1.0, c::BAD), StrokeKind::Inside);
                }
                if resp.has_focus() {
                    ui.painter().rect_stroke(r.shrink(3.0), CornerRadius::same(4), Stroke::new(1.5, c::WHITE), StrokeKind::Inside);
                }
                let tw = ui.fonts_mut(|f| f.layout_no_wrap(play_label.to_owned(), cond(17.0), c::TEXT).size().x);
                let left = r.center().x - (13.0 + 12.0 + tw) / 2.0;
                let cy = r.center().y;
                let h = 13.0 * 0.58;
                let color = if on { c::WHITE } else { c::DIM };
                if ending {
                    ui.painter().rect_filled(Rect::from_center_size(pos2(left + 6.5, cy), vec2(12.0, 12.0)), CornerRadius::same(1), c::BAD);
                } else {
                    ui.painter().add(egui::Shape::convex_polygon(vec![pos2(left, cy - h), pos2(left + 13.0, cy), pos2(left, cy + h)], color, Stroke::NONE));
                }
                paint_text(ui, pos2(left + 25.0, cy), Align2::LEFT_CENTER, play_label, cond(17.0), color);
                clicked = resp.on_hover_text(self.t(if ending { "end_game_tip" } else { "play_tip" })).clicked();
            });
        });

        // The Enter keycap left of PLAY.
        let kw = ui.fonts_mut(|f| f.layout_no_wrap("Enter".to_owned(), small(), c::SUB).size().x) + 16.0;
        let key = Rect::from_min_size(pos2(play_rect.left() - 12.0 - kw, rect.center().y - 11.0), vec2(kw, 22.0));

        // Left: status dot + ready/missing + live active pipeline chips.
        let ok = self.ok();
        let status = if ok { self.t("ready") } else { self.t("missing") };
        ui.painter().circle_filled(pos2(rect.left() + 24.0, rect.center().y), 4.5, if ok { c::GOOD } else { c::CTA });
        let sr = paint_text(ui, pos2(rect.left() + 36.0, rect.center().y), Align2::LEFT_CENTER, status, strong(), if ok { c::TEXT } else { c::CTA });
        let sresp = ui.interact(sr.expand(6.0), ui.scope_id().with("status"), Sense::click());
        if !ok && sresp.on_hover_text(self.t("missing_tip")).clicked() {
            self.page = 0;
        }

        // Active pipeline summary chips beside status, where space permits.
        let mut cx = sr.right() + 18.0;
        let max_chip_x = key.left() - 14.0;
        for (chip, accent) in self.dock_chips() {
            let cw = ui.fonts_mut(|f| f.layout_no_wrap(chip.clone(), small(), c::TEXT).size().x) + 18.0;
            if cx + cw > max_chip_x {
                break;
            }
            let cr = Rect::from_min_size(pos2(cx, rect.center().y - 12.0), vec2(cw, 24.0));
            ui.painter().rect_filled(cr, CornerRadius::same(6), c::CHIP);
            ui.painter().rect_stroke(cr, CornerRadius::same(6), Stroke::new(1.0, if accent { c::ACCENT } else { c::CHIP_LINE }), StrokeKind::Inside);
            paint_text(ui, cr.center(), Align2::CENTER_CENTER, &chip, small(), if accent { c::ACCENT } else { c::SUB });
            cx += cw + 6.0;
        }

        if key.left() > sr.right() + 24.0 {
            let p = ui.painter();
            p.rect_stroke(key, CornerRadius::same(5), Stroke::new(1.0, c::FIELD_LINE), StrokeKind::Inside);
            paint_text(ui, key.center(), Align2::CENTER_CENTER, "Enter", small(), c::SUB);
        }
        let _ = nav_w;
        if clicked && ending {
            self.ask(self.t("m_end_game"), Kind::Question, Then::EndOnly(self.running.1.clone()));
        } else if clicked {
            self.play(ctx, 0);
        }
    }

    // ---- pages ----

}
