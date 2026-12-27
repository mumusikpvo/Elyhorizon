//! The blocky look's Settings page, the native build consent and the settings rows.
use super::*;

impl Launcher {
    pub(crate) fn settings_page(&mut self, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let toggle = switch("auto-install", self.settings.auto_install(), &t).on_click(
            cx.listener(|this, _: &ClickEvent, _, cx| {
                this.settings.install_new_versions = Some(!this.settings.auto_install());
                this.save_settings();
                if this.settings.auto_install() {
                    this.install_update();
                }
                cx.notify();
            }),
        );
        let prune = switch("auto-prune", self.settings.auto_prune(), &t).on_click(cx.listener(
            |this, _: &ClickEvent, _, cx| {
                this.settings.prune_old_versions = Some(!this.settings.auto_prune());
                this.save_settings();
                cx.notify();
            },
        ));
        let show_outdated = switch(
            "show-outdated-versions",
            self.settings.show_outdated_versions,
            &t,
        )
        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
            this.settings.show_outdated_versions = !this.settings.show_outdated_versions;
            this.save_settings();
            cx.notify();
        }));
        // Linux: the launcher's entry in the applications menu (`horizon_launcher::desktop`).
        let menu_entry = switch("desktop-entry", self.settings.desktop_entry(), &t).on_click(
            cx.listener(|this, _: &ClickEvent, _, cx| {
                let on = !this.settings.desktop_entry();
                this.settings.desktop_entry = Some(on);
                this.save_settings();
                let _ = if on {
                    horizon_launcher::desktop::install(backend::exe_path()).map(|_| ())
                } else {
                    horizon_launcher::desktop::remove()
                };
                cx.notify();
            }),
        );
        // macOS: the launcher's command line tool on the PATH (`horizon_launcher::cli_path`).
        let cli_path = switch("cli-path", self.settings.cli_path(), &t).on_click(cx.listener(
            |this, _: &ClickEvent, _, cx| {
                let on = !this.settings.cli_path();
                this.settings.cli_path = Some(on);
                this.save_settings();
                let done = if on {
                    horizon_launcher::cli_path::install(backend::exe_path()).map(|_| ())
                } else {
                    horizon_launcher::cli_path::remove().map(|_| ())
                };
                if let Err(error) = done {
                    // The switch shows what happened, not what was asked: the old
                    // preference comes back and the error says why, so a click retries.
                    this.settings.cli_path = Some(!on);
                    this.save_settings();
                    crate::glass_toast::say(trf(
                        "Could not change the command line tool: {error}",
                        &[("error", &error)],
                    ));
                }
                cx.notify();
            },
        ));
        let horizon = horizon_row_status(
            self.updates.horizon.as_ref().map(update_name),
            self.update_error.as_deref(),
            self.checked.is_some(),
            self.checking_updates,
        );
        let horizon_action = self
            .updates
            .horizon
            .as_ref()
            .filter(|_| self.installing.is_none())
            .map(|_| {
                button("settings-install", "Install", Kind::Secondary, &t)
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.install_update();
                        cx.notify();
                    }))
                    .into_any_element()
            });
        let launcher = match &self.self_update {
            SelfUpdate::Downloading(v, p) => {
                let done = format!("{:.0}", p * 100.);
                let said = trf(
                    "downloading {version}, {percent}%",
                    &[("version", v), ("percent", &done)],
                );
                format!("{}  ·  {said}", backend::VERSION)
            }
            SelfUpdate::Ready(v) => format!(
                "{}  ·  {}",
                backend::VERSION,
                if horizon_launcher::update_handoff::installs_on_close() {
                    trf(
                        "{version} installs when you close Horizon",
                        &[("version", v)],
                    )
                } else {
                    trf("{version} available", &[("version", v)])
                }
            ),
            SelfUpdate::Stuck(Some(e)) => format!(
                "{}  ·  {}",
                backend::VERSION,
                trf("the update failed: {error}", &[("error", e)])
            ),
            SelfUpdate::Stuck(None) => format!(
                "{}  ·  {}",
                backend::VERSION,
                self.launcher_update_help(None)
            ),
            SelfUpdate::Failed(e) => format!(
                "{}  ·  {}",
                backend::VERSION,
                trf("the update failed: {error}", &[("error", e)])
            ),
            SelfUpdate::Idle => launcher_idle_status(
                self.updates
                    .launcher
                    .as_ref()
                    .map(|r| backend::launcher_version(&r.tag).unwrap_or_default()),
                self.checked.is_some(),
                self.checking_updates,
                self.update_error.is_some(),
            ),
        };
        let launcher_action = match &self.self_update {
            SelfUpdate::Ready(_) => Some(
                button("update-settings", "Update now", Kind::Secondary, &t)
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.apply_launcher_update(cx);
                        cx.notify();
                    }))
                    .into_any_element(),
            ),
            SelfUpdate::Stuck(_) if self.launcher_download_available() => {
                let url = backend::download_page(&self.links.website);
                Some(
                    button("download-settings", "Download again", Kind::Secondary, &t)
                        .on_click(move |_, _, cx| cx.open_url(&url))
                        .into_any_element(),
                )
            }
            SelfUpdate::Downloading(..) | SelfUpdate::Stuck(_) => None,
            // A newer launcher is known: the button gets it, rather than checking again.
            SelfUpdate::Idle if self.updates.launcher.is_some() => {
                let release = self.updates.launcher.clone();
                let version = release
                    .as_ref()
                    .and_then(|r| backend::launcher_version(&r.tag))
                    .unwrap_or_default();
                let label = trf("Update to {version}", &[("version", version)]);
                let get = button("update-launcher", label, Kind::Secondary, &t);
                Some(if backend::self_update_allowed() {
                    get.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if let Some(release) = release.clone() {
                            this.update_launcher(release);
                        }
                        cx.notify();
                    }))
                    .into_any_element()
                } else {
                    // This copy doesn't replace itself (a development build, or updates
                    // switched off): the download page has the new one.
                    let url = backend::download_page(&self.links.website);
                    get.on_click(move |_, _, cx| cx.open_url(&url))
                        .into_any_element()
                })
            }
            _ => Some(
                // The glass look's Updates tile has the mockup's filled button.
                button(
                    "check",
                    if self.checking_updates {
                        "Checking…"
                    } else {
                        "Check now"
                    },
                    if t.glass {
                        Kind::Secondary
                    } else {
                        Kind::Ghost
                    },
                    &t,
                )
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.check_updates(true);
                    cx.notify();
                }))
                .into_any_element(),
            ),
        };
        let mono = |s: String| div().font_family(theme::MONO).child(s).into_any_element();
        let plain = |s: &str| div().child(tr(s).to_string()).into_any_element();
        if t.glass {
            return self.glass_settings(
                glass_settings::Built {
                    install: toggle,
                    prune,
                    show_outdated,
                    menu_entry,
                    cli_path,
                    horizon,
                    horizon_action,
                    launcher,
                    launcher_action,
                },
                cx,
            );
        }
        let (accounts, n) = self.account_rows(cx);
        let group = |label: &'static str, icon: &'static str| {
            section_title(label, icon, &t).mt(px(20.)).mb(px(12.))
        };
        div()
            .flex()
            .flex_col()
            .gap(px(32.))
            .child(page_header(
                "Settings",
                "Accounts, updates, and the launcher itself.",
                &t,
            ))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(group("Account", "user").mt_0())
                    .child(accounts)
                    .child(
                        group("Updates", "reload").relative().child(
                            gpui::canvas(
                                {
                                    let slot = self.blocks_updates_top.clone();
                                    move |bounds, _, _| slot.set(Some(bounds.top()))
                                },
                                |_, _, _, _| {},
                            )
                            .absolute()
                            .size_0(),
                        ),
                    )
                    .child(index_row(n + 1, "Horizon", Some(plain(&horizon)), horizon_action, &t))
                    .child(index_row(
                        n + 1,
                        tr("Launcher"),
                        Some(
                            crate::glass_ui::tabular(div())
                                .child(launcher)
                                .into_any_element(),
                        ),
                        launcher_action,
                        &t,
                    ))
                    .child(index_row(
                        n + 1,
                        tr("Install new versions automatically"),
                        Some(plain(
                            "Your selected version only changes if you were playing the newest one.",
                        )),
                        Some(toggle.into_any_element()),
                        &t,
                    ))
                    .child(index_row(
                        n + 2,
                        tr("Delete old versions automatically"),
                        Some(
                            div()
                                .child(trf(
                                    "Keeps the {count} newest, the one in use and the ones your instances use. Deleted versions install again from the Versions page.",
                                    &[("count", &self.settings.keep_newest().to_string())],
                                ))
                                .into_any_element(),
                        ),
                        Some(prune.into_any_element()),
                        &t,
                    ))
                    .child(index_row(
                        n + 3,
                        tr("Show outdated Minecraft versions"),
                        Some(
                            div()
                                .child(tr(
                                    "Show older Minecraft versions in Versions and Instance Settings. Older versions are unsupported and do not receive security or bug fixes.",
                                ))
                                .into_any_element(),
                        ),
                        Some(show_outdated.into_any_element()),
                        &t,
                    ))
                    .child(group("Launcher", "monitor"))
                    .child(self.launcher_theme_row(cx))
                    .child(self.accent_row(cx))
                    .child(self.home_background_row(cx))
                    .child(self.language_row(cx))
                    .child(self.while_playing_row(n + 3, cx))
                    .child(group("Network", "globe"))
                    .child(self.proxy_row(n + 4, cx))
                    .child(self.cert_row(n + 5, cx))
                    .child(group("Game", "gamepad"))
                    .child(self.game_architecture_row(n + 5, cx))
                    .child(self.game_args_row(n + 6, cx))
                    .child(group("AI", "terminal"))
                    .child(self.no_ai_row(n + 6, cx))
                    .child(group("About", "info-box"))
                    .child(self.location_row(n + 9, cx))
                    .child(index_row(
                        n + 10,
                        tr("Logs"),
                        Some(mono(format!(
                            "{}  ·  {}",
                            short(&backend::logs_dir()),
                            tr("crash reports beside it")
                        ))),
                        Some(
                            button("open-logs", "Open", Kind::Secondary, &t)
                                .on_click(|_, _, cx| {
                                    let dir = backend::logs_dir();
                                    let _ = std::fs::create_dir_all(&dir);
                                    crate::glass_toast::open(cx, &dir);
                                })
                                .into_any_element(),
                        ),
                        &t,
                    ))
                    .when(cfg!(target_os = "linux"), |d| {
                        d.child(index_row(
                            n + 11,
                            tr("Applications menu"),
                            Some(plain(if self.settings.desktop_entry() {
                                "Horizon and its icon are in your desktop's menu."
                            } else {
                                "Not in your desktop's menu."
                            })),
                            Some(menu_entry.into_any_element()),
                            &t,
                        ))
                    })
                    .when(cfg!(target_os = "macos"), |d| {
                        d.child(index_row(
                            n + 11,
                            tr("Command line"),
                            Some(plain(if self.settings.cli_path() {
                                "Horizon sets up the command line tool automatically."
                            } else {
                                "Horizon does not set up the command line tool."
                            })),
                            Some(cli_path.into_any_element()),
                            &t,
                        ))
                    }),
            )
            .child(self.collection_section(cx))
            .children(self.agents_section(cx))
    }

    pub(crate) fn native_mod_named(
        &self,
        mod_id: &str,
        manifest_name: Option<&str>,
    ) -> native_consent::NamedMod {
        if let Some(row) = self
            .instance_mods
            .list
            .iter()
            .find(|r| r.native_id() == Some(mod_id))
        {
            // Only a row the browser tracks (`entry`) may show the registry title as-is: a
            // hand-dropped `.hmod` reusing a registry id has no entry, so its manifest name
            // stays untracked (`Name (id)`) and cannot pass as the registry mod.
            if let Some(entry) = &row.entry {
                if !entry.title.trim().is_empty() {
                    return native_consent::NamedMod::new(mod_id, &entry.title);
                }
            }
            let name = row
                .native
                .as_ref()
                .map(|n| n.display_name())
                .unwrap_or(row.name.as_str());
            return native_consent::NamedMod::untracked(mod_id, name);
        }
        if let Some(name) = manifest_name.map(str::trim).filter(|n| !n.is_empty()) {
            return native_consent::NamedMod::untracked(mod_id, name);
        }
        native_consent::NamedMod::untracked(mod_id, mod_id)
    }

    pub(crate) fn request_native_build_consent(&mut self) {
        self.native_consent_build = None;
        let home = self.mods.home();
        let id = self.selected_instance().map(|i| i.id.clone());
        if id
            .as_deref()
            .is_some_and(|id| self.refuse_unreadable(id, &home))
        {
            return;
        }
        // Name the mods never consented to as they now stand; a build refused for having
        // no permission at all has every enabled mod in that set. None left (a stale call)
        // names them all, as before.
        let unconsented = native_status::unconsented_enabled(&self.settings, &home);
        let mods = native_status::enabled_names(&home)
            .into_iter()
            .filter(|(id, _)| unconsented.is_empty() || unconsented.contains(id))
            .map(|(id, manifest_name)| self.native_mod_named(&id, Some(&manifest_name)))
            .collect();
        self.pending_consent = Some(PendingConsent::build(mods, home));
    }

    /// Cancel and Escape share the transition; neither can execute a pending action.
    pub(crate) fn cancel_native_consent(&mut self) {
        self.play_after_build = None;
        self.native_consent_build = None;
        // An update's: only its own copies of the mods are turned off, not the installed ones.
        let _along = self.native_along.take();
        if let Err(error) = native_consent::resolve(
            &mut self.pending_consent,
            false,
            true,
            &mut self.settings,
            &self.mods.home(),
        ) {
            self.mods.message = Some(Err(error));
        }
        self.consent_error = None;
        self.instance_mods_changed();
    }

    pub(crate) fn native_consent(&self, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        // The mods asked about, when known (a build with none enabled names none).
        let name = self
            .pending_consent
            .as_ref()
            .map(|pending| match pending {
                // The Installed variant carries only (source, id), so its title cannot come
                // from `InstallRequest::display_name` (every other variant carries its
                // Project); it is looked up in the registry entries this sheet can see.
                PendingConsent::Install(crate::mods_page::InstallRequest::Installed(
                    source,
                    id,
                )) => self
                    .mods
                    .installed
                    .iter()
                    .find(|e| e.source == *source && e.project == *id && !e.title.trim().is_empty())
                    .map(|e| e.title.trim().to_owned())
                    .unwrap_or_else(|| pending.name()),
                _ => pending.name(),
            })
            .filter(|name| !name.is_empty());
        let build = matches!(self.pending_consent, Some(PendingConsent::Build(..)));
        let bytes = horizon_launcher::rust_toolchain::host().map(|host| host.download_bytes());
        let size = bytes
            .map(storage::format_bytes)
            .unwrap_or_else(|| tr("Unavailable on this platform").into());
        div().absolute().inset_0().occlude().flex().items_center().justify_center().bg(crate::glass_ui::scrim())
            .child(plate(&t).w(px(520.)).p(px(28.)).bg(t.surface).rounded(px(16.)).shadow_lg().flex().flex_col().gap(px(18.))
                .child(div().size(px(48.)).rounded(px(12.)).bg(t.warn.opacity(0.12)).flex().items_center().justify_center().child(crate::glass_ui::icon("information-circle", 26., t.warn)))
                .child(div().text_size(px(24.)).font_weight(FontWeight::BOLD).child(tr("Allow native mods?")))
                .children(name.map(|name| div().w_full().font_weight(FontWeight::BOLD).child(name)))
                .child(tr("These mods are programs that run inside your game. Like any program you install, they can read and change your files. Allow them only if you trust who made them."))
                .children(horizon_launcher::rust_toolchain::installed().is_none().then(|| trf("Horizon will first download a compiler ({size}) to build them.", &[("size", &size)])))
                .children(bytes.is_some().then(|| {
                    div().flex().flex_col().gap(px(4.))
                        .child(crate::location_page::data_path(tr("Build data"), &backend::build_dir()))
                        .children(crate::location_page::move_hint())
                }))
                .child(tr("You can take this permission back in Settings > Storage."))
                .children(self.consent_error.clone().map(|error| div().text_color(t.danger).child(error)))
                .children(bytes.is_none().then(|| div().text_color(t.danger).child(tr("Native mods can't be built on this computer, so they can't be allowed here."))))
                .child(div().flex().justify_end().gap(px(12.))
                    .child(button("native-cancel", "Cancel", Kind::Secondary, &t).w(px(120.)).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.cancel_native_consent();
                        cx.notify();
                    })))
                    .child({
                        let allow = button("native-allow", if build { tr("Allow and build") } else { tr("Allow") }, Kind::Primary, &t).w(px(160.));
                        if bytes.is_none() {
                            disabled(allow)
                        } else {
                            allow.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        match native_consent::resolve(&mut this.pending_consent, true, true, &mut this.settings, &this.mods.home()) {
                            Err(error) if this.pending_consent.is_none() => {
                                this.cancel_native_consent();
                                if let Some(id) = this.selected_instance().map(|i| i.id.clone()) {
                                    this.refuse_native_build(id, error);
                                }
                            }
                            Err(error) => this.consent_error = Some(error),
                            Ok(Some(action)) => { this.consent_error = None; this.storage_revoke_error = None; match action {
                                PendingConsent::Build(..) => this.build_native_allowed(),
                                PendingConsent::Toggle(entry) => this.mods_switch(&entry),
                                PendingConsent::Install(request) => this.mods_install(request),
                                PendingConsent::Github(found, only) => this.github_install(found, only),
                                PendingConsent::Local(m) => {
                                    this.mods.message = horizon_launcher::browser::java::set_enabled(&this.mods.home(), &m.id, true).err().map(Err);
                                    this.instance_mods_changed();
                                }
                            } }
                            Ok(None) => {},
                        }
                        cx.notify();
                    }))
                        }
                    })
                ))
    }

    /// Settings' Game arguments row: the extra arguments the game starts with, kept in
    /// `settings.json` and appended to the launcher's own (quotes group a word with spaces).
    pub(crate) fn game_architecture_row(&self, n: usize, cx: &mut Context<Self>) -> Div {
        if !backend::can_choose_game_architecture() {
            return div();
        }
        let t = self.theme;
        let picker = segments(
            "game-architecture",
            &[
                (backend::GameArchitecture::Auto, "Automatic"),
                (backend::GameArchitecture::X64, "x64"),
                (backend::GameArchitecture::Arm64, "ARM64"),
            ],
            self.settings.game_architecture,
            &t,
            {
                let this = cx.entity().downgrade();
                move |choice, _, cx| {
                    let _ = this.update(cx, |this, cx| {
                        if this.settings.game_architecture == choice {
                            return;
                        }
                        this.settings.game_architecture = choice;
                        this.save_settings();
                        // The release and update lists contain the selected game's assets.
                        this.releases = Load::Loading;
                        this.updates = backend::Updates::default();
                        this.fetch_startup_releases();
                        cx.notify();
                    });
                }
            },
        );
        index_row(
            n,
            tr("Game architecture"),
            Some(
                div()
                    .child(tr(
                        "Automatic follows this launcher's architecture. On Windows ARM, choose x64 or ARM64. Releases without ARM64 use the signed x64 build.",
                    ))
                    .into_any_element(),
            ),
            Some(picker.into_any_element()),
            &t,
        )
    }

    pub(crate) fn game_args_row(&self, n: usize, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let focused = self.args_focused;
        let field = div()
            .id("game-args")
            .track_focus(&self.args_focus)
            .child(crate::pad_nav::field(&self.args_focus))
            .flex()
            .items_center()
            .w(px(300.))
            .h(px(30.))
            .px(px(12.))
            .cut_straight()
            .bg(if focused {
                t.accent.opacity(0.12)
            } else {
                t.well
            })
            .font_family(theme::MONO)
            .text_size(px(12.))
            .cursor_text()
            .child(line_edit::content(
                &self.args_input,
                &t,
                focused,
                false,
                false,
                tr("For example --server-thread"),
            ))
            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                window.focus(&this.args_focus, cx);
                cx.notify();
            }))
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| {
                match line_edit::handle(&mut this.args_input, ev, cx) {
                    line_edit::Key::Pass => return,
                    line_edit::Key::Escape => window.blur(cx),
                    line_edit::Key::Edited => {
                        this.settings.game_args = this.args_input.text().to_string();
                        this.save_settings();
                    }
                    _ => {}
                }
                cx.stop_propagation();
                cx.notify();
            }));
        let field = line_edit::mouse(field, cx, |this| &mut this.args_input);
        if glass_ui::flat() {
            return glass_ui::setting_row_stacked(
                tr("Game arguments"),
                Some(
                    div()
                        .child(tr("Extra arguments for the game, passed through as-is (quotes group a word with spaces). Applies the next time the game starts."))
                        .into_any_element(),
                ),
                glass_ui::wide_field(field, focused).into_any_element(),
            );
        }
        index_row(
            n,
            tr("Game arguments"),
            Some(
                div()
                    .child(tr("Extra arguments for the game, passed through as-is (quotes group a word with spaces). Applies the next time the game starts."))
                    .into_any_element(),
            ),
            Some(field.into_any_element()),
            &t,
        )
    }

    /// Settings' Proxy row: the proxy every download and sign-in goes through, kept in
    /// `settings.json` and read back by `proxy.rs` on each request.
    pub(crate) fn proxy_row(&self, n: usize, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let focused = self.proxy_focused;
        let glass = glass_ui::flat();
        let placeholder = tr("For example http://127.0.0.1:7890");
        let field = div()
            .id("proxy")
            .track_focus(&self.proxy_focus)
            .child(crate::pad_nav::field(&self.proxy_focus))
            .flex()
            .items_center()
            .w(px(300.))
            .h(px(30.))
            .px(px(12.))
            .cut_straight()
            .bg(if focused {
                t.accent.opacity(0.12)
            } else {
                t.well
            })
            .font_family(theme::MONO)
            .text_size(px(12.))
            .cursor_text()
            .child(if glass {
                line_edit::content_in_width(&self.proxy_input, &t, focused, placeholder)
            } else {
                line_edit::content_with(
                    &self.proxy_input,
                    &t,
                    focused,
                    false,
                    false,
                    placeholder.into(),
                )
            })
            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                window.focus(&this.proxy_focus, cx);
                cx.notify();
            }))
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| {
                match line_edit::handle(&mut this.proxy_input, ev, cx) {
                    line_edit::Key::Pass => return,
                    line_edit::Key::Escape => window.blur(cx),
                    line_edit::Key::Edited => this.save_proxy(),
                    _ => {}
                }
                cx.stop_propagation();
                cx.notify();
            }));
        let field = line_edit::mouse(field, cx, |this| &mut this.proxy_input);
        // A half-typed address is no reason to complain; one left behind is.
        let detail = match (
            focused,
            horizon_launcher::proxy::refuse(self.proxy_input.text()),
        ) {
            (false, Some(why)) => div().text_color(t.danger).child(why).into_any_element(),
            _ => div()
                .child(tr(
                    "Downloads, sign-ins and updates go through this proxy (http://host:port, \
                     socks5://host:port). Empty means none: HTTPS_PROXY is used instead when the \
                     launcher was started with one.",
                ))
                .into_any_element(),
        };
        if glass {
            return glass_ui::setting_row_stacked(
                tr("Proxy"),
                Some(detail),
                glass_ui::wide_field(field, focused).into_any_element(),
            );
        }
        index_row(
            n,
            tr("Proxy"),
            Some(detail),
            Some(field.into_any_element()),
            &t,
        )
    }

    /// Settings' Custom Certificate row: the path to a self-signed cert.
    pub(crate) fn cert_row(&self, n: usize, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let focused = self.cert_focused;
        let glass = glass_ui::flat();
        let placeholder = tr("Path to certificate (PEM/DER)");
        let field = div()
            .id("cert-path")
            .track_focus(&self.cert_focus)
            .flex()
            .items_center()
            .w(px(300.))
            .h(px(30.))
            .px(px(12.))
            .cut_straight()
            .bg(if focused {
                t.accent.opacity(0.12)
            } else {
                t.well
            })
            .font_family(theme::MONO)
            .text_size(px(12.))
            .cursor_text()
            .child(if glass {
                line_edit::content_in_width(&self.cert_input, &t, focused, placeholder)
            } else {
                line_edit::content_with(
                    &self.cert_input,
                    &t,
                    focused,
                    false,
                    false,
                    placeholder.into(),
                )
            })
            .child(crate::pad_nav::field(&self.cert_focus))
            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                window.focus(&this.cert_focus, cx);
                cx.notify();
            }))
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| {
                match line_edit::handle(&mut this.cert_input, ev, cx) {
                    line_edit::Key::Pass => return,
                    line_edit::Key::Escape => window.blur(cx),
                    line_edit::Key::Edited => this.save_cert(),
                    _ => {}
                }
                cx.stop_propagation();
                cx.notify();
            }));
        let field = line_edit::mouse(field, cx, |this| &mut this.cert_input);
        let detail = match (&self.cert_error, focused) {
            (Some(err), false) => div()
                .text_color(t.danger)
                .child(err.clone())
                .into_any_element(),
            _ => div()
                .child(tr(
                    "Path to a custom certificate file to trust (e.g. for a local proxy). \
     WARNING: This certificate will be trusted for ALL launcher HTTPS requests, including Ely.by OAuth sign-in. \
     Empty means none: SSL_CERT_FILE is used instead when the launcher was started with one.",
                ))
                .into_any_element(),
        };

        if glass {
            return glass_ui::setting_row_stacked(
                tr("Custom Certificate"),
                Some(detail),
                glass_ui::wide_field(field, focused).into_any_element(),
            );
        }
        index_row(
            n,
            tr("Custom Certificate"),
            Some(detail),
            Some(field.into_any_element()),
            &t,
        )
    }

    /// Keeps the Proxy field in `settings.json`, and tells the parts that build their own agents
    /// (`horizon-port-pack`) which proxy to use.
    pub(crate) fn save_proxy(&mut self) {
        let value = self.proxy_input.text().trim().to_owned();
        self.settings.proxy = (!value.is_empty()).then_some(value);
        self.save_settings();
        horizon_launcher::proxy::announce(
            self.settings.proxy.clone(),
            self.settings.custom_cert_path.clone(),
        );
    }

    /// Keeps the Certificate field in `settings.json` and validates the path.
    pub(crate) fn save_cert(&mut self) {
        let value = self.cert_input.text().trim().to_owned();
        self.cert_error = None;

        if !value.is_empty() {
            if let Err(err) = horizon_launcher::proxy::validate_cert_file(&value) {
                self.cert_error = Some(tr(&err).to_string());
                return;
            }
        }

        self.settings.custom_cert_path = (!value.is_empty()).then_some(value);
        self.save_settings();
        horizon_launcher::proxy::announce(
            self.settings.proxy.clone(),
            self.settings.custom_cert_path.clone(),
        );
    }

    /// The selected identity provider and the Offline Mode player name.
    pub(crate) fn account_rows(&mut self, cx: &mut Context<Self>) -> (Div, usize) {
        let t = self.theme;
        let mode = match self.settings.auth_mode {
            backend::AuthMode::Offline => tr("Offline Mode"),
            backend::AuthMode::Ely => tr("Ely.by"),
        };
        let ely = button("account-ely-sign-in", "Sign in with Ely.by", Kind::Secondary, &t)
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.start_ely_sign_in();
                cx.notify();
            }));
        let sign_out = button("account-ely-sign-out", "Sign out of Ely.by", Kind::Ghost, &t)
            .when(self.settings.auth_mode == backend::AuthMode::Ely, |b| {
                b.on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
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
                }))
            });
        let offline = button("account-use-offline", "Use Offline Mode", Kind::Ghost, &t)
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.settings.auth_mode = backend::AuthMode::Offline;
                this.save_settings();
                this.ely_status = Some(tr("Offline Mode selected."));
                cx.notify();
            }));
        let provider = index_row(1, trf("Game account · {mode}", &[("mode", &mode)]),
            Some(div().child(tr("Ely.by uses account authentication. Offline Mode uses a local username and does not contact account services.")).into_any_element()),
            Some(div().flex().gap(px(6.)).child(ely).child(offline).child(sign_out).into_any_element()), &t);
        let field = div().track_focus(&self.offline_name_focus)
            .child(crate::pad_nav::field(&self.offline_name_focus))
            .flex().items_center().w(px(220.)).h(px(30.)).px(px(10.))
            .bg(if self.offline_name_focused { t.accent.opacity(0.12) } else { t.well })
            .font_family(theme::MONO).text_size(px(12.)).cursor_text()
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
        let field = line_edit::mouse(field, cx, |this| &mut this.offline_name_input);
        let username = index_row(2, tr("Offline username"),
            Some(div().child(tr("Use 1–16 letters, numbers or underscores.")).into_any_element()),
            Some(field.into_any_element()), &t);
        (div().flex().flex_col().child(provider).child(username), 2)
    }

}

#[cfg(test)]
mod tests {
    use super::{horizon_row_status, launcher_idle_status};
    use crate::backend;

    #[test]
    fn an_in_flight_check_says_checking_not_the_last_outcome() {
        // #24102's shape: a check already completed once (checked), a new
        // one is running, and no update was found yet. The tiles must say
        // so instead of repeating the previous "up to date".
        assert_eq!(horizon_row_status(None, None, true, true), "Checking…");
        assert_eq!(
            launcher_idle_status(None, true, true, false),
            format!("{}  ·  Checking…", backend::VERSION)
        );
        // A stale error does not mask the in-flight check either.
        assert_eq!(
            horizon_row_status(None, Some("boom"), true, true),
            "Checking…"
        );
    }

    #[test]
    fn a_finished_check_says_its_outcome() {
        assert_eq!(horizon_row_status(None, None, true, false), "Up to date");
        assert_eq!(horizon_row_status(None, Some("boom"), false, false), "boom");
        assert_eq!(
            launcher_idle_status(Some("v0.2.110"), true, false, false),
            format!("{}  ·  v0.2.110 available", backend::VERSION)
        );
        assert_eq!(
            launcher_idle_status(None, true, false, true),
            backend::VERSION.to_string()
        );
    }
}
