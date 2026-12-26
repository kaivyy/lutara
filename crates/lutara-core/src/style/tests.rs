use super::*;

#[allow(clippy::module_inception)] // Test file convention matching sibling modules.
mod tests {
    use super::*;

    #[test]
    fn theme_variant_and_local_overrides_have_explicit_precedence() {
        let accent = Color::rgb(10, 20, 30);
        let theme = Theme::dark().accent(accent, Color::rgb(240, 245, 255));
        let primary = ButtonStyle::default().resolve(
            theme,
            ButtonVariant::Primary,
            false,
            Interaction::default(),
        );
        assert_eq!(
            (primary.fill, primary.foreground),
            (accent, theme.colors.on_primary)
        );
        let custom = ButtonStyle {
            fill: Some(Color::rgb(60, 75, 90)),
            foreground: Some(Color::rgb(250, 250, 250)),
            focus: Some(accent),
            radius: Some(14),
            ..ButtonStyle::default()
        };
        let paint = |disabled, hovered, pressed| {
            custom.resolve(
                theme,
                ButtonVariant::Outline,
                disabled,
                Interaction {
                    focused: true,
                    hovered,
                    pressed,
                },
            )
        };
        assert_eq!(paint(false, false, false).fill, custom.fill.unwrap());
        assert_eq!(paint(false, true, false).fill, Color::rgb(79, 93, 106));
        assert_eq!(paint(false, true, true).fill, Color::rgb(102, 114, 125));
        let disabled = paint(true, true, true);
        assert_eq!(
            (disabled.fill, disabled.foreground),
            (theme.colors.secondary, theme.colors.muted)
        );
        assert_eq!(
            (disabled.border, disabled.focus, disabled.radius),
            (Some(theme.colors.border), accent, 14)
        );
    }

    #[test]
    fn ghost_and_destructive_variants_follow_interaction_and_disabled_rules() {
        let theme = Theme::light();
        let idle = ButtonStyle::default().resolve(
            theme,
            ButtonVariant::Ghost,
            false,
            Interaction::default(),
        );
        assert_eq!(idle.fill.3, 0);
        let hovered = ButtonStyle::default().resolve(
            theme,
            ButtonVariant::Ghost,
            false,
            Interaction {
                hovered: true,
                ..Interaction::default()
            },
        );
        assert_eq!(hovered.fill, theme.colors.secondary);
        let danger = ButtonStyle::default().resolve(
            theme,
            ButtonVariant::Destructive,
            false,
            Interaction::default(),
        );
        assert_eq!(
            (danger.fill, danger.foreground),
            (theme.colors.danger, theme.colors.on_danger)
        );
    }

    #[test]
    fn default_light_and_dark_themes_meet_wcag_aa_contrast() {
        for (name, theme) in [
            ("light", Theme::light()),
            ("dark", Theme::dark()),
            ("studio", Theme::studio()),
            ("studio_light", Theme::studio_light()),
            ("obsidian", Theme::obsidian()),
            ("slate", Theme::slate()),
            ("zinc", Theme::zinc()),
            ("zinc_dark", Theme::zinc_dark()),
            ("editorial", Theme::editorial()),
            ("editorial_dark", Theme::editorial_dark()),
        ] {
            let c = theme.colors;
            for (pair, a, b, min) in [
                ("fg/bg", c.foreground, c.background, 4.5),
                ("fg/surface", c.foreground, c.surface, 4.5),
                ("fg/elevated", c.foreground, c.surface_elevated, 4.5),
                ("fg/secondary", c.foreground, c.secondary, 4.5),
                ("muted/bg", c.muted, c.background, 4.5),
                ("muted/surface", c.muted, c.surface, 4.5),
                ("muted/elevated", c.muted, c.surface_elevated, 4.5),
                ("muted/secondary", c.muted, c.secondary, 4.5),
                ("on_primary/primary", c.on_primary, c.primary, 4.5),
                ("on_accent/accent", c.on_accent, c.accent, 4.5),
                ("on_danger/danger", c.on_danger, c.danger, 4.5),
                ("border/bg", c.border, c.background, 3.0),
                ("border/surface", c.border, c.surface, 3.0),
                ("focus/bg", c.focus, c.background, 3.0),
                ("focus/surface", c.focus, c.surface, 3.0),
                ("accent/surface", c.accent_ink(), c.surface, 4.5),
                ("label/input", c.muted, c.input_surface(), 4.5),
                ("selected", c.foreground, c.selected_surface(), 4.5),
                ("success/surface", c.success, c.surface, 3.0),
                ("warning/surface", c.warning, c.surface, 3.0),
                ("danger/surface", c.danger, c.surface, 3.0),
            ] {
                let ratio = a.contrast_ratio(b);
                eprintln!("contrast {name} {pair} {ratio:.3}");
                assert!(
                    ratio >= min,
                    "{name} {pair} contrast {ratio:.2}:1 below {min:.1}:1"
                );
            }
            for variant in [
                ButtonVariant::Primary,
                ButtonVariant::Secondary,
                ButtonVariant::Outline,
                ButtonVariant::Destructive,
            ] {
                for state in [
                    Interaction::default(),
                    Interaction {
                        hovered: true,
                        ..Default::default()
                    },
                    Interaction {
                        pressed: true,
                        ..Default::default()
                    },
                ] {
                    let paint = ButtonStyle::default().resolve(theme, variant, false, state);
                    let ratio = paint.fill.contrast_ratio(paint.foreground);
                    eprintln!("button {name} {variant:?} {state:?} ratio={ratio:.3}");
                    assert!(ratio >= 4.5, "{name} {variant:?} {ratio}");
                }
            }
            for variant in [
                BadgeVariant::Neutral,
                BadgeVariant::Accent,
                BadgeVariant::Success,
                BadgeVariant::Warning,
                BadgeVariant::Danger,
            ] {
                let (fill, ink, _) = variant.resolve(theme);
                let ratio = ink.contrast_ratio(fill);
                assert!(
                    ratio >= 4.5,
                    "{name} badge {variant:?} contrast {ratio:.2}:1 below 4.5:1"
                );
            }
        }
    }
}
