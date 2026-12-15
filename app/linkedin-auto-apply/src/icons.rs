//! Ícones vetoriais mínimos desenhados com o painter do egui.
//!
//! Grelha 24×24 com traço fino, sem fontes nem dependências externas. Cada
//! ícone é desenhado dentro do `Rect` indicado, na cor pedida.

use eframe::egui::{self, Color32, Painter, Pos2, Rect, Stroke};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Home,
    List,
    Clock,
    User,
    Search,
    Chat,
    Chart,
    History,
    Globe,
    Play,
    Pause,
    Stop,
    Check,
    ArrowRight,
    Edit,
    File,
    Shield,
    Lock,
    Bell,
    Plus,
    Folder,
    Moon,
    Sun,
}

/// Desenha o ícone centrado num quadrado de `size` px (ocupa espaço no layout).
pub fn draw(ui: &mut egui::Ui, icon: Icon, size: f32, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(egui::Vec2::splat(size), egui::Sense::hover());
    paint(ui.painter(), rect, icon, color);
}

/// Pinta o ícone dentro de `rect` (o lado menor define a escala).
pub fn paint(painter: &Painter, rect: Rect, icon: Icon, color: Color32) {
    let side = rect.width().min(rect.height());
    let scale = side / 24.0;
    let origin = Pos2::new(
        rect.center().x - 12.0 * scale,
        rect.center().y - 12.0 * scale,
    );
    let at = |x: f32, y: f32| Pos2::new(origin.x + x * scale, origin.y + y * scale);
    let stroke = Stroke::new((1.8 * scale).max(1.3), color);

    let path = |pts: &[(f32, f32)]| {
        let points: Vec<Pos2> = pts.iter().map(|&(x, y)| at(x, y)).collect();
        painter.add(egui::Shape::line(points, stroke));
    };
    let circle = |cx: f32, cy: f32, r: f32| {
        painter.circle_stroke(at(cx, cy), r * scale, stroke);
    };

    match icon {
        Icon::Home => {
            path(&[(3.5, 11.5), (12.0, 4.5), (20.5, 11.5)]);
            path(&[(5.8, 10.0), (5.8, 19.5), (18.2, 19.5), (18.2, 10.0)]);
        }
        Icon::List => {
            circle(6.0, 7.0, 0.9);
            circle(6.0, 12.0, 0.9);
            circle(6.0, 17.0, 0.9);
            path(&[(10.0, 7.0), (19.5, 7.0)]);
            path(&[(10.0, 12.0), (19.5, 12.0)]);
            path(&[(10.0, 17.0), (19.5, 17.0)]);
        }
        Icon::Clock => {
            circle(12.0, 12.0, 8.0);
            path(&[(12.0, 7.5), (12.0, 12.0), (15.0, 14.0)]);
        }
        Icon::User => {
            circle(12.0, 8.0, 3.6);
            path(&[
                (5.0, 20.0),
                (5.5, 17.5),
                (8.0, 15.6),
                (12.0, 15.0),
                (16.0, 15.6),
                (18.5, 17.5),
                (19.0, 20.0),
            ]);
        }
        Icon::Search => {
            circle(11.0, 11.0, 6.5);
            path(&[(16.0, 16.0), (20.0, 20.0)]);
        }
        Icon::Chat => {
            path(&[
                (4.5, 5.5),
                (19.5, 5.5),
                (19.5, 15.5),
                (9.5, 15.5),
                (4.5, 19.5),
                (4.5, 5.5),
            ]);
        }
        Icon::Chart => {
            path(&[(5.0, 19.5), (5.0, 13.5)]);
            path(&[(12.0, 19.5), (12.0, 6.5)]);
            path(&[(19.0, 19.5), (19.0, 10.5)]);
        }
        Icon::History => {
            circle(12.0, 12.0, 8.0);
            path(&[(12.0, 7.5), (12.0, 12.0), (15.0, 14.0)]);
            path(&[(4.0, 8.0), (4.0, 4.5), (7.5, 4.5)]);
        }
        Icon::Globe => {
            circle(12.0, 12.0, 8.0);
            path(&[(4.0, 12.0), (20.0, 12.0)]);
            path(&[
                (12.0, 4.0),
                (14.6, 7.6),
                (15.2, 12.0),
                (14.6, 16.4),
                (12.0, 20.0),
            ]);
            path(&[
                (12.0, 4.0),
                (9.4, 7.6),
                (8.8, 12.0),
                (9.4, 16.4),
                (12.0, 20.0),
            ]);
        }
        Icon::Play => {
            painter.add(egui::Shape::convex_polygon(
                vec![at(8.0, 5.0), at(19.0, 12.0), at(8.0, 19.0)],
                color,
                Stroke::NONE,
            ));
        }
        Icon::Pause => {
            painter.rect_filled(
                Rect::from_min_max(at(7.0, 5.0), at(10.0, 19.0)),
                egui::Rounding::same(1.0),
                color,
            );
            painter.rect_filled(
                Rect::from_min_max(at(14.0, 5.0), at(17.0, 19.0)),
                egui::Rounding::same(1.0),
                color,
            );
        }
        Icon::Stop => {
            painter.rect_filled(
                Rect::from_min_max(at(6.0, 6.0), at(18.0, 18.0)),
                egui::Rounding::same(2.0),
                color,
            );
        }
        Icon::Check => {
            path(&[(5.0, 12.5), (10.0, 17.5), (19.0, 7.0)]);
        }
        Icon::ArrowRight => {
            path(&[(5.0, 12.0), (19.0, 12.0)]);
            path(&[(13.0, 6.0), (19.0, 12.0), (13.0, 18.0)]);
        }
        Icon::Edit => {
            path(&[
                (4.0, 20.0),
                (8.5, 19.0),
                (19.0, 8.5),
                (15.5, 5.0),
                (5.0, 15.5),
                (4.0, 20.0),
            ]);
        }
        Icon::File => {
            path(&[
                (6.0, 3.5),
                (14.0, 3.5),
                (18.5, 8.0),
                (18.5, 20.5),
                (6.0, 20.5),
                (6.0, 3.5),
            ]);
            path(&[(14.0, 3.5), (14.0, 8.0), (18.5, 8.0)]);
        }
        Icon::Shield => {
            path(&[
                (12.0, 3.5),
                (19.5, 6.5),
                (19.5, 12.0),
                (12.0, 20.5),
                (4.5, 12.0),
                (4.5, 6.5),
                (12.0, 3.5),
            ]);
        }
        Icon::Lock => {
            painter.rect_stroke(
                Rect::from_min_max(at(6.0, 11.0), at(18.0, 20.0)),
                egui::Rounding::same(2.0 * scale),
                stroke,
            );
            circle(12.0, 9.5, 3.2);
        }
        Icon::Bell => {
            path(&[
                (6.0, 17.0),
                (6.0, 11.0),
                (8.0, 7.5),
                (12.0, 6.5),
                (16.0, 7.5),
                (18.0, 11.0),
                (18.0, 17.0),
                (20.0, 17.0),
                (4.0, 17.0),
            ]);
            path(&[(10.0, 20.0), (14.0, 20.0)]);
        }
        Icon::Plus => {
            path(&[(12.0, 5.0), (12.0, 19.0)]);
            path(&[(5.0, 12.0), (19.0, 12.0)]);
        }
        Icon::Folder => {
            path(&[
                (3.5, 6.5),
                (9.0, 6.5),
                (11.0, 8.5),
                (20.5, 8.5),
                (20.5, 18.5),
                (3.5, 18.5),
                (3.5, 6.5),
            ]);
        }
        Icon::Moon => {
            path(&[
                (16.8, 5.4),
                (13.0, 4.4),
                (8.8, 5.8),
                (6.0, 9.0),
                (5.2, 13.0),
                (6.4, 16.8),
                (9.4, 19.3),
                (13.2, 20.0),
                (16.8, 18.6),
                (14.2, 16.6),
                (12.4, 13.6),
                (12.2, 10.4),
                (13.6, 7.4),
                (16.8, 5.4),
            ]);
        }
        Icon::Sun => {
            circle(12.0, 12.0, 4.2);
            path(&[(12.0, 2.5), (12.0, 5.0)]);
            path(&[(12.0, 19.0), (12.0, 21.5)]);
            path(&[(2.5, 12.0), (5.0, 12.0)]);
            path(&[(19.0, 12.0), (21.5, 12.0)]);
            path(&[(5.3, 5.3), (7.0, 7.0)]);
            path(&[(17.0, 17.0), (18.7, 18.7)]);
            path(&[(18.7, 5.3), (17.0, 7.0)]);
            path(&[(7.0, 17.0), (5.3, 18.7)]);
        }
    }
}
