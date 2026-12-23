use super::*;

impl Ui {
    /// Delay pointer hints only. Keyboard hints remain immediate.
    pub fn set_tooltip_delay(&mut self, milliseconds: u16) {
        self.motion.tooltip_ms = milliseconds;
        self.motion.tooltip = None;
    }

    /// Configure the grace window during which moving to the next tooltip opens immediately
    /// without waiting for the full delay again (default `400` ms, `0` disables).
    pub fn set_tooltip_grace(&mut self, milliseconds: u16) {
        self.motion.tooltip_grace_ms = milliseconds;
        if milliseconds == 0 {
            self.motion.tooltip_warm_until = None;
        }
    }

    /// Configure finite transition duration in milliseconds (clamped to `40..=600`).
    pub fn set_transition_duration(&mut self, milliseconds: u16) {
        self.motion.transition_ms = u64::from(milliseconds.clamp(40, 600));
    }

    /// Configure interpolation curve for finite transitions.
    pub fn set_transition_easing(&mut self, easing: Easing) {
        self.motion.easing = easing;
    }

    /// Configure the analytic spring used for control glides (Switch, Slider, Card elevation).
    pub fn set_control_spring(&mut self, spring: Spring) {
        self.motion.control_spring = spring;
    }

    /// Demand-driven bounded diagnostics for UI-level effect limits (zero allocation when empty).
    pub fn effect_diagnostics(&self) -> &[EffectDiagnostic] {
        self.motion.diagnostics.as_deref().unwrap_or(&[])
    }

    pub(in crate::ui) fn motion_state(&self) -> [Option<ElementId>; 4] {
        [
            self.hover,
            self.pointer.filter(|id| Some(*id) == self.hover),
            self.pressed_key.map(|(_, id)| id),
            self.focus,
        ]
    }
    pub(in crate::ui) fn cancel_transitions(&mut self) {
        let had_lens = self.motion.tab_lenses.iter().any(|t| t.animating);
        if !self.motion.fades.is_empty()
            || !self.motion.scalars.is_empty()
            || !self.motion.overlay_fades.is_empty()
            || had_lens
        {
            self.motion.fades.clear();
            self.motion.scalars.clear();
            self.motion.overlay_fades.clear();
            self.motion.exiting_overlays.clear();
            for t in &mut self.motion.tab_lenses {
                t.snap();
            }
            self.invalidate();
        }
    }
    /// Opt in to smooth themed control transitions (buttons, switches, sliders, cards, overlays,
    /// and sliding liquid-glass tab capsules). Focus outlines remain immediate.
    pub fn set_transitions(&mut self, enabled: bool) {
        if self.motion.transitions != enabled {
            self.motion.transitions = enabled;
            self.motion.fades.clear();
            self.motion.scalars.clear();
            self.motion.overlay_fades.clear();
            self.motion.exiting_overlays.clear();
            for t in &mut self.motion.tab_lenses {
                t.snap();
            }
            self.invalidate();
        }
    }
    pub fn set_reduced_motion(&mut self, reduced: bool) {
        if self.motion.reduced != reduced {
            self.motion.reduced = reduced;
            self.point_accents();
            self.motion.fades.clear();
            self.motion.scalars.clear();
            self.motion.overlay_fades.clear();
            self.motion.exiting_overlays.clear();
            for t in &mut self.motion.tab_lenses {
                t.snap();
            }
            self.motion.phase = 0;
            self.motion.shimmer_phase = 0;
            self.motion.pulse_phase = 0;
            self.invalidate();
        }
    }
    /// Earliest useful wakeup. None means the host can sleep indefinitely.
    pub fn next_frame(&self) -> Option<Duration> {
        let m = &self.motion;
        let spin = (m.spinning && !m.reduced).then(|| {
            if m.transitions {
                16
            } else {
                STEP - m.phase % STEP
            }
        });
        let shimmer = (m.shimmering && !m.reduced).then_some(16);
        let pulse = (m.pulsing && !m.reduced).then_some(16);
        let fade = m
            .fades
            .iter()
            .map(|f| f.duration.saturating_sub(f.elapsed).min(16))
            .min();
        let scalar = (!m.scalars.is_empty() && !m.reduced).then_some(16);
        let tab_lens = (!m.reduced && m.tab_lenses.iter().any(|t| t.animating)).then_some(16);
        let overlay = m
            .overlay_fades
            .iter()
            .map(|f| f.duration.saturating_sub(f.elapsed).min(16))
            .min();
        let overlay_exit = m
            .exiting_overlays
            .iter()
            .map(|f| f.duration.saturating_sub(f.elapsed).min(16))
            .min();
        spin.into_iter()
            .chain(shimmer)
            .chain(pulse)
            .chain(fade)
            .chain(scalar)
            .chain(tab_lens)
            .chain(overlay)
            .chain(overlay_exit)
            .chain(m.lit.then_some(16))
            .chain(m.tooltip.map(|(_, remaining)| remaining))
            .min()
            .map(Duration::from_millis)
    }

    /// Supply elapsed active time in whole milliseconds. Late frames skip missed steps.
    pub fn advance_motion(&mut self, elapsed: Duration) -> bool {
        let dt = elapsed.as_millis().min(u128::from(u64::MAX)) as u64;
        if dt == 0 {
            return false;
        }
        self.motion.clock_ms = self.motion.clock_ms.saturating_add(dt);
        let mut changed = self.motion.lit;
        let mut repaint_geometry = false;
        if changed {
            self.step_accents(dt)
        }
        let m = &mut self.motion;
        if m.spinning && !m.reduced {
            let old = m.phase;
            m.phase = (old.saturating_add(dt)) % SPIN_WRAP;
            if m.transitions {
                changed = true;
            } else {
                changed |= dt >= STEP || old / STEP != m.phase / STEP;
            }
        }
        if m.shimmering && !m.reduced {
            let old = m.shimmer_phase;
            m.shimmer_phase = (old + dt) % SHIMMER_PERIOD;
            if m.shimmer_phase != old {
                changed = true;
                repaint_geometry = true;
            }
        } else {
            m.shimmer_phase = 0;
        }
        if m.pulsing && !m.reduced {
            let old = m.pulse_phase;
            m.pulse_phase = (old + dt) % PULSE_PERIOD;
            if m.pulse_phase != old {
                changed = true;
                repaint_geometry = true;
            }
        } else {
            m.pulse_phase = 0;
        }
        m.fades.retain_mut(|f| {
            let old = f.color();
            f.elapsed = f.elapsed.saturating_add(dt).min(f.duration);
            changed |= f.color() != old;
            f.elapsed < f.duration
        });
        let spring = m.control_spring;
        let dt_sec = dt as f64 / 1000.0;
        m.scalars.retain_mut(|s| {
            let old = s.value;
            let (x, v) = spring.step_scalar(s.value - s.target, s.velocity, dt_sec);
            let done = x.abs() < 0.002 && v.abs() < 0.01;
            if done {
                s.value = s.target;
                s.velocity = 0.0;
            } else {
                s.value = s.target + x;
                s.velocity = v;
            }
            if (s.value - old).abs() > 1e-4 {
                changed = true;
                repaint_geometry = true;
            }
            !done
        });
        m.overlay_fades.retain_mut(|f| {
            let old = f.alpha();
            f.elapsed = f.elapsed.saturating_add(dt).min(f.duration);
            if (f.alpha() - old).abs() > 1e-3 {
                changed = true;
                repaint_geometry = true;
            }
            f.elapsed < f.duration
        });
        m.exiting_overlays.retain_mut(|f| {
            f.elapsed = f.elapsed.saturating_add(dt).min(f.duration);
            changed = true;
            repaint_geometry = true;
            f.elapsed < f.duration
        });
        if !m.reduced {
            let mut rem = dt.min(4000);
            for t in &mut m.tab_lenses {
                if !t.animating {
                    continue;
                }
                let old = (
                    t.cx,
                    t.w,
                    t.left_edge,
                    t.right_edge,
                    t.swell,
                    t.tail_cx,
                    t.wobble_x,
                    t.wobble_y,
                );
                let mut left = rem;
                while left > 0 && t.animating {
                    let step_ms = left.min(16);
                    t.step_slice(step_ms as f64 / 1000.0);
                    left -= step_ms;
                }
                if dt > 4000 && t.animating && !t.pressed {
                    t.snap();
                }
                let now = (
                    t.cx,
                    t.w,
                    t.left_edge,
                    t.right_edge,
                    t.swell,
                    t.tail_cx,
                    t.wobble_x,
                    t.wobble_y,
                );
                if (now.0 - old.0).abs() > 1e-3
                    || (now.1 - old.1).abs() > 1e-3
                    || (now.2 - old.2).abs() > 1e-3
                    || (now.3 - old.3).abs() > 1e-3
                    || (now.4 - old.4).abs() > 1e-4
                    || (now.5 - old.5).abs() > 1e-3
                    || (now.6 - old.6).abs() > 1e-4
                    || (now.7 - old.7).abs() > 1e-4
                    || !t.animating
                {
                    changed = true;
                    repaint_geometry = true;
                }
                rem = dt.min(4000);
            }
        }
        if changed {
            if repaint_geometry {
                m.only_motion = false;
                self.pending = true;
            } else if !self.pending {
                m.only_motion = true;
                self.pending = true;
            }
        }
        if let Some((id, remaining)) = m.tooltip {
            if remaining > dt {
                m.tooltip = Some((id, remaining - dt))
            } else {
                m.tooltip = None;
                if self.hover == Some(id) && self.open.is_empty() {
                    self.show(id, None, None);
                    changed |= !self.open.is_empty();
                }
            }
        }
        changed
    }

    // Start once, on actual entry. Reconciliation and later pointer events
    // must not make a settled panel translucent again.
    // Distance-scaled defaults: tooltips feel crisp (150ms), menus/popovers balanced (180ms),
    // and modal dialogs deliberate (240ms) at the default 120ms control fade.
    pub(in crate::ui) fn overlay_entered(&mut self, owner: ElementId) {
        let m = &mut self.motion;
        if m.transitions && !m.reduced {
            let base = m.transition_ms;
            let duration = match owner.role {
                crate::ui::Role::Tooltip => (base.saturating_mul(5) / 4).clamp(150, 600),
                crate::ui::Role::Dialog => base.saturating_mul(2).clamp(240, 600),
                _ => (base.saturating_mul(3) / 2).clamp(180, 600),
            };
            m.overlay_fades.retain(|f| f.owner != owner);
            m.overlay_fades.push(OverlayFade {
                owner,
                elapsed: 0,
                duration,
                easing: m.easing,
            });
        }
    }

    pub(in crate::ui) fn overlay_exited(
        &mut self,
        role: crate::ui::Role,
        panel: crate::Rect,
        view: Option<crate::Rect>,
        surface: crate::ui::overlay::OverlaySurface,
        theme_radius: u8,
        colors: crate::Palette,
    ) {
        let m = &mut self.motion;
        if !m.transitions || m.reduced {
            return;
        }
        let base = m.transition_ms;
        // ~60% of entrance durations so dismissals feel crisp and unobtrusive.
        let duration = match role {
            crate::ui::Role::Tooltip => (base.saturating_mul(3) / 4).clamp(90, 360),
            crate::ui::Role::Dialog => (base.saturating_mul(5) / 4).clamp(150, 360),
            _ => base.clamp(110, 360),
        };
        if m.exiting_overlays.len() >= 4 {
            m.exiting_overlays.remove(0);
        }
        m.exiting_overlays.push(ExitingOverlay {
            panel,
            view,
            surface,
            theme_radius,
            colors,
            is_dialog: role == crate::ui::Role::Dialog,
            elapsed: 0,
            duration,
            easing: m.easing,
        });
    }

    pub(in crate::ui) fn sync_motion(
        &mut self,
        previous: Option<&Layout>,
        before: [Option<ElementId>; 4],
    ) {
        if previous.is_some() || !self.open.is_empty() || !self.motion.cards.is_empty() {
            self.bind_accents(previous);
        }
        let m = &mut self.motion;
        if previous.is_some() || !self.open.is_empty() || m.spinning {
            m.spinning = self.layout.nodes.iter().any(|node| {
                let is_spinner = !node.leaf.disabled
                    && matches!(
                        node.leaf.appearance,
                        Appearance::Visual(Visual::Spinner(spec)) if spec.active
                    )
                    && node
                        .visible
                        .is_some_and(|v| v.intersect(spinner_bounds(node)).is_some());
                let is_loading_btn = matches!(
                    &node.leaf.appearance,
                    Appearance::Button(
                        ButtonAppearance::Themed {
                            extras: Some(ex), ..
                        },
                        _,
                    ) if ex.loading
                ) && node.visible.is_some();
                is_spinner || is_loading_btn
            });
            if !m.spinning {
                m.phase = 0
            }
        }
        m.shimmering = !m.reduced
            && self.layout.nodes.iter().any(|node| {
                node.visible.is_some()
                    && matches!(
                        node.leaf.appearance,
                        Appearance::Visual(Visual::Skeleton { shimmer: true, .. })
                    )
            });
        if !m.shimmering {
            m.shimmer_phase = 0;
        }
        m.pulsing = !m.reduced
            && self.layout.nodes.iter().any(|node| {
                node.visible.is_some()
                    && matches!(
                        node.leaf.appearance,
                        Appearance::Visual(Visual::Badge { pulse: true, .. })
                    )
            });
        if !m.pulsing {
            m.pulse_phase = 0;
        }
        m.fades.retain(|f| {
            self.layout
                .nodes
                .iter()
                .any(|n| n.leaf.id == f.id && n.visible.is_some())
        });
        m.scalars.retain(|s| {
            let base_id = ElementId {
                option: None,
                ..s.id
            };
            self.layout.nodes.iter().any(|n| {
                (n.leaf.id == s.id || (matches!(s.id.option, Some(1 | 2)) && n.leaf.id == base_id))
                    && n.visible.is_some()
            })
        });
        m.overlay_fades
            .retain(|f| self.open.iter().any(|o| o.owner == f.owner));
        self.sync_tab_lenses();
        let m = &mut self.motion;
        if m.reduced || !m.transitions {
            return;
        }
        let duration = m.transition_ms;
        let easing = m.easing;
        for node in self.layout.nodes.iter().filter(|n| n.visible.is_some()) {
            let id = node.leaf.id;
            let state = self.interaction(id);
            if id.role != crate::ui::Role::Tab
                && let Some(to) = fill(node, state)
            {
                let old = if let Some(layout) = previous {
                    let Some(old) = layout
                        .nodes
                        .iter()
                        .find(|n| n.leaf.id == id && n.visible.is_some())
                    else {
                        continue;
                    };
                    old
                } else {
                    node
                };
                if let Some(from) = fill(
                    old,
                    Interaction {
                        hovered: before[0] == Some(id),
                        pressed: before[1] == Some(id) || before[2] == Some(id),
                        focused: before[3] == Some(id),
                    },
                ) && from != to
                    && old.leaf.theme.colors.background == node.leaf.theme.colors.background
                {
                    let fades = &mut self.motion.fades;
                    let from = if let Some(i) = fades.iter().position(|f| f.id == id) {
                        fades.swap_remove(i).color()
                    } else {
                        from
                    };
                    if from != to {
                        fades.push(Fade {
                            id,
                            from,
                            to,
                            elapsed: 0,
                            duration,
                            easing,
                        });
                    }
                }
            }
            // Control scalar springs (Switch knob glide, Slider thumb glide, Card elevation lift).
            let card_hit = self
                .cursor
                .is_some_and(|(x, y)| node.visible.is_some_and(|v| v.contains(x, y)));
            let cur_hov = state.hovered || (node.leaf.id.role == crate::ui::Role::Card && card_hit);
            let cur_prs = state.pressed
                || (node.leaf.id.role == crate::ui::Role::Card
                    && card_hit
                    && self.pointer.is_some());
            if let Some(target) = control_scalar(node, &self.layout, cur_hov, cur_prs) {
                let old = previous.and_then(|l| {
                    l.nodes
                        .iter()
                        .find(|n| n.leaf.id == id && n.visible.is_some())
                        .map(|old_node| (old_node, l))
                });
                let old_val = if let Some((old_node, old_layout)) = old {
                    let prev_hov = before[0] == Some(id);
                    let prev_prs = before[1] == Some(id) || before[2] == Some(id);
                    control_scalar(old_node, old_layout, prev_hov, prev_prs)
                } else if node.leaf.id.role == crate::ui::Role::Card {
                    Some(if before[1].is_some() { 0.5 } else { 0.0 })
                } else {
                    None
                };
                if let Some(slot) = self.motion.scalars.iter_mut().find(|s| s.id == id) {
                    slot.target = target;
                } else if let Some(from) = old_val
                    && (from - target).abs() > 1e-4
                {
                    self.motion.scalars.push(ScalarSpring {
                        id,
                        value: from,
                        target,
                        velocity: 0.0,
                    });
                }
            }
            // Zero-RAM optional thumb press/drag swell spring on Slider / RangeSlider.
            if let Appearance::Slider { visual, .. } = &node.leaf.appearance {
                let (sw, sh) = crate::ui::slider::SliderVisual::press_swell_pct(visual.as_deref());
                if sw > 0 || sh > 0 {
                    let swell_id = ElementId {
                        option: Some(1),
                        ..id
                    };
                    let target = if !node.leaf.disabled && state.pressed {
                        1.0
                    } else {
                        0.0
                    };
                    let prev_pressed =
                        !node.leaf.disabled && (before[1] == Some(id) || before[2] == Some(id));
                    let from = if prev_pressed { 1.0 } else { 0.0 };
                    if let Some(slot) = self.motion.scalars.iter_mut().find(|s| s.id == swell_id) {
                        slot.target = target;
                    } else if (from - target).abs() > 1e-4 {
                        self.motion.scalars.push(ScalarSpring {
                            id: swell_id,
                            value: from,
                            target,
                            velocity: 0.0,
                        });
                    }
                }
            }
            // Switch knob elastic press stretch (`0.0` at rest -> zero overhead unless pressed).
            if matches!(node.leaf.appearance, Appearance::Switch { .. }) {
                let stretch_id = ElementId {
                    option: Some(1),
                    ..id
                };
                let target = if !node.leaf.disabled && state.pressed {
                    1.0
                } else {
                    0.0
                };
                let prev_pressed =
                    !node.leaf.disabled && (before[1] == Some(id) || before[2] == Some(id));
                let from = if prev_pressed { 1.0 } else { 0.0 };
                if let Some(slot) = self.motion.scalars.iter_mut().find(|s| s.id == stretch_id) {
                    slot.target = target;
                } else if (from - target).abs() > 1e-4 {
                    self.motion.scalars.push(ScalarSpring {
                        id: stretch_id,
                        value: from,
                        target,
                        velocity: 0.0,
                    });
                }
            }
            // Opt-in icon hover/focus micro-motion on themed buttons (`0 B` when IconMotion::None).
            if let Appearance::Button(
                ButtonAppearance::Themed {
                    extras: Some(ex), ..
                },
                _,
            ) = &node.leaf.appearance
                && ex.icon_motion != crate::IconMotion::None
            {
                let icon_id = ElementId {
                    option: Some(2),
                    ..id
                };
                let active_now = !node.leaf.disabled && (state.hovered || state.focused);
                let target = if active_now { 1.0 } else { 0.0 };
                let prev_active =
                    !node.leaf.disabled && (before[0] == Some(id) || before[3] == Some(id));
                let from = if prev_active { 1.0 } else { 0.0 };
                if let Some(slot) = self.motion.scalars.iter_mut().find(|s| s.id == icon_id) {
                    slot.target = target;
                } else if (from - target).abs() > 1e-4 {
                    self.motion.scalars.push(ScalarSpring {
                        id: icon_id,
                        value: from,
                        target,
                        velocity: 0.0,
                    });
                }
            }
        }
    }

    fn sync_tab_lenses(&mut self) {
        // Track active Role::Tab indicators across TabList groups (Liquid Glass, solid pill,
        // or underline). Zero allocation when no tabs are mounted.
        let mut seen = Vec::new();
        for node in self.layout.nodes.iter().filter(|n| n.visible.is_some()) {
            if node.leaf.id.role != crate::ui::Role::Tab {
                continue;
            }
            let Appearance::Button(
                ButtonAppearance::Themed {
                    variant,
                    style,
                    accents,
                    extras,
                    ..
                },
                true,
            ) = &node.leaf.appearance
            else {
                continue;
            };
            let state = self.interaction(node.leaf.id);
            let paint = style.resolve(node.leaf.theme, *variant, node.leaf.disabled, state);
            let visual = match accents
                .as_deref()
                .and_then(crate::ui::accents::Accents::surface_fx)
            {
                Some(crate::ui::accents::SurfaceFx::Liquid(glass)) => TabVisual::Liquid(glass),
                Some(crate::ui::accents::SurfaceFx::Blur(blur)) => TabVisual::Blur(blur),
                None if paint.fill.3 > 0 || paint.border.is_some() => {
                    TabVisual::Pill { fill: paint.fill }
                }
                None => TabVisual::Underline(style.focus.unwrap_or(node.leaf.theme.colors.accent)),
            };
            let pill_stretch = extras.as_deref().is_some_and(|ex| ex.tab_stretch);
            let stretch = matches!(visual, TabVisual::Underline(_))
                || (matches!(visual, TabVisual::Pill { .. }) && pill_stretch);
            let key = self.layout.groups[node.group].key();
            seen.push(key);
            let [l, t, r, b] = node.bounds.edges();
            let cx = f64::from(l.saturating_add(r)) * 0.5;
            let cy = f64::from(t.saturating_add(b)) * 0.5;
            let w = f64::from(r.saturating_sub(l).max(1));
            let h = f64::from(b.saturating_sub(t).max(1));
            let pressed = !node.leaf.disabled && state.pressed;
            let is_light = node.leaf.theme.colors.is_light();
            let is_liquid = matches!(visual, TabVisual::Liquid(_));
            let animated = self.motion.transitions && !self.motion.reduced;
            if let Some(lens) = self.motion.tab_lenses.iter_mut().find(|x| x.key == key) {
                lens.cy = cy;
                lens.h = h;
                lens.visual = visual;
                lens.stretch = stretch;
                lens.border = paint.border;
                lens.border_width = paint.border_width;
                lens.radius = paint.radius;
                lens.shadow = paint.shadow;
                lens.shadow_color = paint.shadow_color;
                lens.shadow_offset = paint.shadow_offset;
                lens.is_light = is_light;
                if lens.selected != node.leaf.id.key() {
                    lens.selected = node.leaf.id.key();
                    lens.target_cx = cx;
                    lens.target_w = w;
                    lens.pressed = pressed;
                    if animated {
                        if is_liquid {
                            lens.swell_target = 1.0;
                            lens.v_swell = lens.v_swell.max(5.2);
                        }
                        lens.animating = true;
                    } else {
                        lens.snap();
                    }
                } else if is_liquid && lens.pressed != pressed {
                    lens.pressed = pressed;
                    if animated {
                        lens.swell_target = if pressed { 1.0 } else { 0.0 };
                        if pressed {
                            lens.v_swell = lens.v_swell.max(3.5);
                        }
                        lens.animating = true;
                    } else {
                        lens.snap();
                    }
                } else if !lens.animating {
                    lens.pressed = pressed;
                    lens.target_cx = cx;
                    lens.target_w = w;
                    lens.snap();
                } else {
                    lens.pressed = pressed;
                    lens.target_cx = cx;
                    lens.target_w = w;
                }
            } else {
                self.motion.tab_lenses.push(TabLens {
                    key,
                    selected: node.leaf.id.key(),
                    cx,
                    target_cx: cx,
                    vx: 0.0,
                    w,
                    target_w: w,
                    vw: 0.0,
                    swell: 0.0,
                    swell_target: 0.0,
                    v_swell: 0.0,
                    wobble_x: 0.0,
                    v_wobble_x: 0.0,
                    wobble_y: 0.0,
                    v_wobble_y: 0.0,
                    tail_cx: cx,
                    v_tail_cx: 0.0,
                    left_edge: cx - w * 0.5,
                    v_left: 0.0,
                    right_edge: cx + w * 0.5,
                    v_right: 0.0,
                    stretch,
                    animating: false,
                    pressed,
                    cy,
                    h,
                    visual,
                    border: paint.border,
                    border_width: paint.border_width,
                    radius: paint.radius,
                    shadow: paint.shadow,
                    shadow_color: paint.shadow_color,
                    shadow_offset: paint.shadow_offset,
                    is_light,
                });
            }
        }
        self.motion.tab_lenses.retain(|t| seen.contains(&t.key));
    }

    #[cfg(feature = "text")]
    pub(in crate::ui) fn tab_indicator(&self, group: usize) -> Option<TabIndicator> {
        if !self.motion.transitions || self.motion.reduced {
            return None;
        }
        let key = self.layout.groups[group].key();
        let t = self
            .motion
            .tab_lenses
            .iter()
            .find(|x| x.key == key && x.animating)?;
        match t.visual {
            TabVisual::Liquid(glass) => {
                let cfg = glass.motion_config();
                let clip = if cfg.swell_y > 0 {
                    self.layout.floating_clip(group)?
                } else {
                    self.layout.groups[group]
                        .geometry
                        .visible_bounds
                        .or_else(|| self.layout.floating_clip(group))?
                };
                let swell = t.swell.clamp(-0.08, 1.18) as f32;
                let vel_stretch = if cfg.swell_x > 0 {
                    (t.vx.abs() as f32 / 3400.0).clamp(0.0, 0.05)
                } else {
                    0.0
                };
                let sx = (1.0
                    + (f32::from(cfg.swell_x) * 0.01) * swell
                    + vel_stretch
                    + t.wobble_x as f32)
                    .clamp(0.88, 1.32);
                let sy = if cfg.swell_y > 0 {
                    (1.0 + (f32::from(cfg.swell_y) * 0.01) * swell - 0.22 * vel_stretch
                        + t.wobble_y as f32)
                        .clamp(0.88, 1.50)
                } else {
                    1.0
                };
                let draw_w = (t.w as f32 * sx).round().max(16.0);
                let draw_h = (t.h as f32 * sy).round().max(16.0);
                let left = (t.cx as f32 - draw_w * 0.5).round() as i32;
                let top = (t.cy as f32 - draw_h * 0.5).round() as i32;
                let bounds = crate::Rect::new(left, top, draw_w as i32, draw_h as i32);
                let pill_cap = (draw_h.min(draw_w) * 0.5).clamp(1.0, 255.0) as u8;
                let radius = t.radius.min(pill_cap);

                let max_tail = f32::from(cfg.droplet_tail);
                let (raw_lag, tail_blend) = if max_tail > 0.5 {
                    let lag_signed = (t.tail_cx - t.cx) as f32;
                    let clamped = lag_signed.clamp(-max_tail, max_tail);
                    let mag = clamped.abs();
                    if mag > 3.5 {
                        (
                            clamped.round() as i8,
                            (mag * 0.72).clamp(6.0, 16.0).round() as u8,
                        )
                    } else {
                        (0, 0)
                    }
                } else {
                    (0, 0)
                };
                let (blur, opt) = crate::core::liquid_parts(&glass);
                let (frost_r, tint, sat, con) = crate::core::backdrop_parts(blur);
                let s01 = swell.clamp(0.0, 1.0);
                let dyn_frost = (f32::from(frost_r) * (1.0 - 0.85 * s01)).round() as u8;
                let dyn_tint_a = ((f32::from(tint.3) * (1.0 - 0.58 * s01)).round() as u8).max(10);
                let dyn_glass = glass
                    .frost(dyn_frost)
                    .tint(Color(tint.0, tint.1, tint.2, dyn_tint_a))
                    .saturation(sat.saturating_add((14.0 * s01) as u8).min(175))
                    .contrast(con)
                    .refraction(opt.displacement.saturating_add((6.0 * s01) as u8).min(24))
                    .magnification(opt.magnification.saturating_add((7.0 * s01) as u8).min(122))
                    .dispersion(opt.dispersion.saturating_add((5.0 * s01) as u8).min(20))
                    .rim_light(opt.rim_light.saturating_add((22.0 * s01) as u8).min(150))
                    .specular(opt.specular.saturating_add((20.0 * s01) as u8).min(190))
                    .droplet_tail(if tail_blend > 0 { raw_lag } else { 0 }, 0, tail_blend);
                let base_shadow = match t.shadow {
                    Some(0) => 0,
                    Some(s) => s.saturating_add((5.0 * s01) as u8).min(24),
                    None => 6u8.saturating_add((5.0 * s01) as u8).min(18),
                };
                let shadow_offset = match t.shadow_offset {
                    Some((dx, dy)) => (i32::from(dx), i32::from(dy)),
                    None => (0, 2 + (3.0 * s01).round() as i32),
                };
                Some(TabIndicator::Over(TabLensFrame {
                    bounds,
                    clip,
                    radius,
                    glass: dyn_glass,
                    border: t.border,
                    border_width: t.border_width,
                    shadow_blur: base_shadow,
                    shadow_color: t.shadow_color,
                    shadow_offset,
                    is_light: t.is_light,
                }))
            }
            TabVisual::Blur(blur) => {
                let clip = self.layout.groups[group]
                    .geometry
                    .visible_bounds
                    .or_else(|| self.layout.floating_clip(group))?;
                let draw_w = (t.w as f32).round().max(12.0);
                let draw_h = (t.h as f32).round().max(12.0);
                let left = (t.cx as f32 - draw_w * 0.5).round() as i32;
                let top = (t.cy as f32 - draw_h * 0.5).round() as i32;
                let bounds = crate::Rect::new(left, top, draw_w as i32, draw_h as i32);
                let pill_cap = (draw_h.min(draw_w) * 0.5).clamp(1.0, 255.0) as u8;
                Some(TabIndicator::Behind(TabSolidFrame {
                    bounds,
                    clip,
                    radius: t.radius.min(pill_cap),
                    fill: Color(0, 0, 0, 0),
                    blur: Some(blur),
                    border: t.border,
                    border_width: t.border_width,
                    shadow_blur: t.shadow.unwrap_or(4),
                    shadow_color: t.shadow_color,
                    shadow_offset: t.shadow_offset,
                    is_light: t.is_light,
                }))
            }
            TabVisual::Pill { fill } => {
                let clip = self.layout.groups[group]
                    .geometry
                    .visible_bounds
                    .or_else(|| self.layout.floating_clip(group))?;
                let draw_w = (t.w as f32).round().max(12.0);
                let draw_h = (t.h as f32).round().max(12.0);
                let left = (t.cx as f32 - draw_w * 0.5).round() as i32;
                let top = (t.cy as f32 - draw_h * 0.5).round() as i32;
                let bounds = crate::Rect::new(left, top, draw_w as i32, draw_h as i32);
                let pill_cap = (draw_h.min(draw_w) * 0.5).clamp(1.0, 255.0) as u8;
                Some(TabIndicator::Behind(TabSolidFrame {
                    bounds,
                    clip,
                    radius: t.radius.min(pill_cap),
                    fill,
                    blur: None,
                    border: t.border,
                    border_width: t.border_width,
                    shadow_blur: t.shadow.unwrap_or(0),
                    shadow_color: t.shadow_color,
                    shadow_offset: t.shadow_offset,
                    is_light: t.is_light,
                }))
            }
            TabVisual::Underline(color) => {
                if self.layout.groups[group].vertical_axis {
                    return None;
                }
                let clip = self.layout.groups[group]
                    .geometry
                    .visible_bounds
                    .or_else(|| self.layout.floating_clip(group))?;
                let draw_w = (t.w as f32 - 12.0).round().max(8.0);
                let left = (t.cx as f32 - draw_w * 0.5).round() as i32;
                let bottom = (t.cy + t.h * 0.5).round() as i32;
                let bounds = crate::Rect::new(left, bottom.saturating_sub(3), draw_w as i32, 3);
                Some(TabIndicator::Behind(TabSolidFrame {
                    bounds,
                    clip,
                    radius: 2,
                    fill: color,
                    blur: None,
                    border: None,
                    border_width: 0,
                    shadow_blur: 0,
                    shadow_color: None,
                    shadow_offset: None,
                    is_light: t.is_light,
                }))
            }
        }
    }

    #[cfg(feature = "text")]
    pub(in crate::ui) fn toggle_progress(&self, id: ElementId, on: bool) -> f32 {
        if !self.motion.transitions || self.motion.reduced {
            return if on { 1.0 } else { 0.0 };
        }
        self.motion
            .scalars
            .iter()
            .find(|s| s.id == id)
            .map_or(if on { 1.0 } else { 0.0 }, |s| {
                s.value.clamp(0.0, 1.0) as f32
            })
    }

    #[cfg(feature = "text")]
    pub(in crate::ui) fn slider_progress_with(
        &self,
        id: ElementId,
        state: crate::ui::SliderState,
        range: Option<crate::ui::slider::RangeTrack>,
    ) -> f32 {
        let (vmin, vmax) = range.map_or((state.min, state.max), |r| (r.full_min, r.full_max));
        let span = (i64::from(vmax) - i64::from(vmin)).max(1) as f32;
        let committed = (i64::from(state.value) - i64::from(vmin)) as f32 / span;
        if !self.motion.transitions || self.motion.reduced {
            return committed;
        }
        self.motion
            .scalars
            .iter()
            .find(|s| s.id == id)
            .map_or(committed, |s| s.value.clamp(0.0, 1.0) as f32)
    }

    #[cfg(feature = "text")]
    pub(in crate::ui) fn slider_swell(&self, id: ElementId, pressed: bool, enabled: bool) -> f32 {
        let target = if enabled && pressed { 1.0 } else { 0.0 };
        if !self.motion.transitions || self.motion.reduced {
            return target;
        }
        let swell_id = ElementId {
            option: Some(1),
            ..id
        };
        self.motion
            .scalars
            .iter()
            .find(|s| s.id == swell_id)
            .map_or(target, |s| s.value.clamp(0.0, 1.35) as f32)
    }

    #[cfg(feature = "text")]
    pub(in crate::ui) fn switch_stretch(&self, id: ElementId, pressed: bool, enabled: bool) -> f32 {
        let target = if enabled && pressed { 1.0 } else { 0.0 };
        if !self.motion.transitions || self.motion.reduced {
            return target;
        }
        let stretch_id = ElementId {
            option: Some(1),
            ..id
        };
        self.motion
            .scalars
            .iter()
            .find(|s| s.id == stretch_id)
            .map_or(target, |s| s.value.clamp(0.0, 1.35) as f32)
    }

    #[cfg(feature = "text")]
    pub(in crate::ui) fn button_icon_motion_t(&self, id: ElementId, active: bool) -> f32 {
        let target = if active { 1.0 } else { 0.0 };
        if !self.motion.transitions || self.motion.reduced {
            return target;
        }
        let icon_id = ElementId {
            option: Some(2),
            ..id
        };
        self.motion
            .scalars
            .iter()
            .find(|s| s.id == icon_id)
            .map_or(target, |s| s.value.clamp(-0.35, 1.35) as f32)
    }

    #[cfg(feature = "text")]
    pub(in crate::ui) fn shimmer_progress(&self) -> Option<f32> {
        if !self.motion.shimmering || self.motion.reduced {
            return None;
        }
        let u = (self.motion.shimmer_phase as f32 / SHIMMER_PERIOD as f32).clamp(0.0, 1.0);
        Some(Easing::ExpoOut.eval(u).clamp(0.0, 1.0))
    }

    #[cfg(feature = "text")]
    pub(in crate::ui) fn pulse_progress(&self) -> Option<f32> {
        if !self.motion.pulsing || self.motion.reduced {
            return None;
        }
        let u = (self.motion.pulse_phase as f32 / PULSE_PERIOD as f32).clamp(0.0, 1.0);
        Some(Easing::ExpoOut.eval(u).clamp(0.0, 1.0))
    }

    #[cfg(feature = "text")]
    pub(in crate::ui) fn progress_value(&self, id: ElementId, percent: u8) -> f32 {
        let committed = f32::from(percent.min(100)) / 100.0;
        if !self.motion.transitions || self.motion.reduced {
            return committed;
        }
        self.motion
            .scalars
            .iter()
            .find(|s| s.id == id)
            .map_or(committed, |s| s.value.clamp(0.0, 1.0) as f32)
    }

    #[cfg(feature = "text")]
    pub(in crate::ui) fn card_lift(&self, node: &Node) -> f32 {
        if node.leaf.id.role != crate::ui::Role::Card
            || !self.motion.transitions
            || self.motion.reduced
        {
            return 0.0;
        }
        self.motion
            .scalars
            .iter()
            .find(|s| s.id == node.leaf.id)
            .map_or_else(
                || {
                    let hit = self
                        .cursor
                        .is_some_and(|(x, y)| node.visible.is_some_and(|r| r.contains(x, y)));
                    control_scalar(node, &self.layout, hit, hit && self.pointer.is_some())
                        .unwrap_or_default() as f32
                },
                |s| s.value.clamp(0.0, 1.5) as f32,
            )
    }

    #[cfg(feature = "text")]
    pub(in crate::ui) fn overlay_alpha(&self, owner: ElementId) -> f32 {
        if !self.motion.transitions || self.motion.reduced {
            return 1.0;
        }
        self.motion
            .overlay_fades
            .iter()
            .find(|f| f.owner == owner)
            .map_or(1.0, OverlayFade::alpha)
    }

    #[cfg(feature = "text")]
    pub(in crate::ui) fn overlay_alpha_for_node(&self, index: usize) -> Option<f32> {
        if !self.motion.transitions || self.motion.reduced || self.motion.overlay_fades.is_empty() {
            return None;
        }
        let open = self.overlay_at(index)?;
        let alpha = self.overlay_alpha(open.owner);
        (alpha < 0.999).then_some(alpha)
    }

    #[cfg(feature = "text")]
    pub(in crate::ui) fn overlay_offset_y(&self, open: &crate::ui::overlay::Open) -> i32 {
        if open.rich || !self.motion.transitions || self.motion.reduced {
            return 0;
        }
        let alpha = self.overlay_alpha(open.owner);
        if alpha >= 0.999 {
            return 0;
        }
        let rem = 1.0 - alpha;
        if open.owner.role == crate::ui::Role::Dialog {
            (rem * 8.0).round() as i32
        } else {
            let owner_y = self
                .layout
                .nodes
                .iter()
                .find(|n| n.leaf.id == open.owner)
                .map(|n| n.bounds.top());
            let dir = match owner_y {
                Some(top) if open.panel.top() < top => 1.0,
                _ => -1.0,
            };
            (rem * 4.0 * dir).round() as i32
        }
    }

    #[cfg(feature = "text")]
    pub(in crate::ui) fn button_fill(&self, node: &Node, base: Color) -> Color {
        if !self.motion.transitions {
            return fill(node, self.interaction(node.leaf.id)).unwrap_or(base);
        }
        self.motion
            .fades
            .iter()
            .find(|f| f.id == node.leaf.id)
            .map(Fade::color)
            .unwrap_or_else(|| fill(node, self.interaction(node.leaf.id)).unwrap_or(base))
    }

    #[cfg(feature = "text")]
    pub(in crate::ui) fn spinner_time_ms(&self, node: &Node) -> Option<u64> {
        let active = match &node.leaf.appearance {
            Appearance::Visual(Visual::Spinner(spec)) => spec.active && !node.leaf.disabled,
            Appearance::Button(
                ButtonAppearance::Themed {
                    extras: Some(ex), ..
                },
                _,
            ) => ex.loading,
            _ => false,
        };
        if !active || self.motion.reduced {
            None
        } else if self.motion.transitions {
            Some(self.motion.phase)
        } else {
            Some((self.motion.phase / STEP) * STEP)
        }
    }

    #[cfg(feature = "text")]
    pub(crate) fn refresh_motion(&self, scene: &mut crate::Scene) -> bool {
        use crate::core::Paint;
        let motion = scene_motion(scene);
        if !self.motion.only_motion || motion.is_empty() {
            return false;
        }
        for slot in 0..motion.len() {
            let (index, cmd, dot) = scene_motion(scene)[slot];
            let node = &self.layout.nodes[index];
            let paint = &mut scene_paint_mut(scene)[cmd];
            match paint {
                Paint::Effect {
                    effect: crate::core::Effect::Accent(field),
                    ..
                } => {
                    let Some(a) = crate::ui::accents::decorated(node) else {
                        return false;
                    };
                    a.apply(field, dot.expect("accent layer") as usize);
                }
                Paint::Mask {
                    bounds,
                    scale,
                    coverage,
                    ..
                } => {
                    let Some(layer) = dot else {
                        continue;
                    };
                    let (variant, stroke_q) = match &node.leaf.appearance {
                        Appearance::Visual(Visual::Spinner(spec)) => (spec.variant, spec.stroke_q),
                        Appearance::Button(
                            ButtonAppearance::Themed {
                                extras: Some(ex), ..
                            },
                            _,
                        ) => (ex.spinner_variant, 0),
                        _ => continue,
                    };
                    let px = bounds.right().saturating_sub(bounds.left()).max(1) as u16;
                    *coverage = crate::ui::visual_paint::rasterize_spinner_layer(
                        variant,
                        stroke_q,
                        *scale,
                        px,
                        self.spinner_time_ms(node),
                        layer,
                    );
                }
                Paint::Solid(_, c) | Paint::Rounded { color: c, .. } => {
                    *c = match dot {
                        Some(_) => *c,
                        None => self.button_fill(node, *c),
                    };
                }
                _ => {
                    unreachable!("only flat fills, accents, and spinner masks have motion bindings")
                }
            };
        }
        true
    }
}

pub(in crate::ui) fn spinner_bounds(node: &Node) -> crate::Rect {
    let side = match &node.leaf.appearance {
        Appearance::Visual(Visual::Spinner(spec)) => i32::from(spec.size).clamp(10, 64),
        _ => 20,
    };
    let bw = node.bounds.right().saturating_sub(node.bounds.left());
    let bh = node
        .bounds
        .bottom()
        .saturating_sub(node.bounds.top())
        .max(side);
    let left = if node.leaf.text.is_empty() && bw > side {
        node.bounds.left().saturating_add((bw - side) / 2)
    } else {
        node.bounds.left()
    };
    let top = node.bounds.top().saturating_add((bh - side) / 2);
    crate::Rect::new(left, top, side, side)
}
