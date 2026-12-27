//! Settings → Account: choose an Ely.by identity or a local Offline Mode profile.
use super::*;
use crate::glass_ui::{self as ui, white};
use horizon_theme::glass::ink;

impl Launcher {
    pub(super) fn glass_account(&mut self, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let active_ely = self.settings.auth_mode == backend::AuthMode::Ely;
        let offline = self.settings.auth_mode == backend::AuthMode::Offline;
        let status = self.ely_status.clone().unwrap_or_else(|| {
            if active_ely { tr("Ely.by is selected for the next game launch.") }
            else { tr("Choose Ely.by or Offline Mode for the next game launch.") }
        });
        let offline_field = div()
            .track_focus(&self.offline_name_focus)
            .child(crate::pad_nav::field(&self.offline_name_focus))
            .flex().items_center().w(px(220.)).h(px(34.)).px(px(12.))
            .rounded(px(8.))
            .bg(if self.offline_name_focused { t.accent.opacity(0.12) } else { t.well })
            .font_family(horizon_theme::glass::FONT).text_size(px(13.)).cursor_text()
            .child(line_edit::content_in_width(&self.offline_name_input, &t, self.offline_name_focused, "Player name"))
            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                this.offline_name_focused = true;
                window.focus(&this.offline_name_focus, cx);
                cx.notify();
            }))
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| {
                match line_edit::handle(&mut this.offline_name_input, ev, cx) {
                    line_edit::Key::Pass => return,
                    line_edit::Key::Escape => {
                        this.offline_name_input = line_edit::LineEdit::new(this.settings.offline_name.clone(), 16, 32);
                        this.offline_name_focused = false;
                        window.blur(cx);
                    }
                    line_edit::Key::Edited => {
                        this.settings.offline_name = this.offline_name_input.text().to_string();
                        this.save_settings();
                    }
                    _ => {}
                }
                cx.stop_propagation();
                cx.notify();
            }));
        let offline_field = line_edit::mouse(offline_field, cx, |this| &mut this.offline_name_input);
        let ely_button = keyboard(
            div().id("account-ely-sign-in").flex().items_center().justify_center().gap(px(8.))
                .h(px(42.)).px(px(16.)).rounded(px(9.))
                .bg(if active_ely { t.accent } else { white(0.08) })
                .cursor_pointer().text_color(white(ink::FULL)).font_weight(FontWeight::SEMIBOLD)
                .child(tr("Sign in with Ely.by")),
            &t,
        ).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
            this.start_ely_sign_in();
            cx.notify();
        }));
        let sign_out_button = keyboard(
            div().id("account-ely-sign-out").flex().items_center().justify_center()
                .h(px(42.)).px(px(16.)).rounded(px(9.)).bg(white(0.06))
                .cursor_pointer().text_color(white(ink::FULL))
                .child(tr("Sign out of Ely.by")),
            &t,
        ).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
            match horizon_launcher::ely::sign_out() {
                Ok(()) => {
                    this.settings.auth_mode = backend::AuthMode::Offline;
                    this.settings.ely_name = None;
                    this.ely_status = Some(tr("Signed out of Ely.by."));
                    this.save_settings();
                }
                Err(error) => this.ely_status = Some(error),
            }
            cx.notify();
        }));
        let offline_button = keyboard(
            div().id("account-use-offline").flex().items_center().justify_center().gap(px(8.))
                .h(px(42.)).px(px(16.)).rounded(px(9.))
                .bg(if offline { t.accent } else { white(0.08) })
                .cursor_pointer().text_color(white(ink::FULL)).font_weight(FontWeight::SEMIBOLD)
                .child(tr("Use Offline Mode")),
            &t,
        ).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
            this.settings.auth_mode = backend::AuthMode::Offline;
            this.save_settings();
            this.ely_status = Some(tr("Offline Mode selected. The game will use your local player name."));
            cx.notify();
        }));
        div().flex().flex_col().gap(px(14.))
            .child(div().font_family(horizon_theme::glass::DISPLAY_FONT).font_weight(FontWeight::SEMIBOLD)
                .text_size(px(22.)).text_color(white(ink::FULL)).child(tr("Game account")))
            .child(ui::text(14., FontWeight::NORMAL, 0.65).line_height(px(21.))
                .child(tr("Microsoft sign-in is not required. Choose an Ely.by account for Ely.by authentication, or play locally without an account.")))
            .child(div().flex().flex_wrap().gap(px(10.)).child(ely_button).child(offline_button)
                .when(active_ely, |d| d.child(sign_out_button)))
            .child(div().flex().items_center().gap(px(10.))
                .child(ui::text(13., FontWeight::SEMIBOLD, 0.8).child(tr("Offline username")))
                .child(offline_field))
            .child(ui::text(13., FontWeight::NORMAL, 0.6).line_height(px(19.)).child(status))
    }
}
