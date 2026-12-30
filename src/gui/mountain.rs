// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! The mountain: the main route as a ridge line, green as far as you've come.
use gtk::cairo;
use gtk::prelude::*;
use phosphor_climb::game::Game;

/// Camps along the ridge, as parts of the drawing's width and height
const SPOTS: [(f64, f64); 5] = [(0.07, 0.86), (0.29, 0.66), (0.50, 0.50), (0.70, 0.33), (0.86, 0.13)];
const CAMPS: [(&str, &str); 4] = [("base", "Base Camp"), ("rhcsa", "RHCSA"), ("wall", "RHCE"), ("heights", "Specialist")];
/// The ridge between camps: a few bends each, so it reads as rock
const BENDS: [(f64, f64); 3] = [(0.28, 0.42), (0.50, 0.35), (0.76, 0.86)];

fn ridge() -> Vec<(f64, f64)> {
    let mut v = vec![SPOTS[0]];
    for w in SPOTS.windows(2) {
        let ((ax, ay), (bx, by)) = (w[0], w[1]);
        v.extend(BENDS.iter().map(|(t, u)| (ax + (bx - ax) * t, ay + (by - ay) * u)));
        v.push((bx, by));
    }
    v
}

/// How far up the main route, in camps: 1.5 is halfway from RHCSA to RHCE.
pub fn progress(g: &Game) -> f64 {
    let part: Vec<f64> = CAMPS.iter().map(|(id, _)| g.reached(id)).collect();
    let full = part.iter().take_while(|p| **p >= 1.0).count();
    full as f64 + part.get(full).copied().unwrap_or(0.0)
}

/// `shown` is where the climber is drawn, which glides toward `progress`. `pulse` runs 0 to 1.
pub fn draw(area: &gtk::DrawingArea, c: &cairo::Context, w: i32, h: i32, g: &Game, shown: f64, pulse: f64) {
    let (w, h) = (f64::from(w), f64::from(h));
    let fg = area.color();
    let (r, gr, b) = (f64::from(fg.red()), f64::from(fg.green()), f64::from(fg.blue()));
    let line = |a: f64| c.set_source_rgba(r, gr, b, a);
    let green = || c.set_source_rgb(0.29, 0.87, 0.50);
    let at = |(x, y): (f64, f64)| (x * w, y * (h - 34.0) + 6.0);
    let pts: Vec<(f64, f64)> = ridge().into_iter().map(at).collect();
    c.set_line_join(cairo::LineJoin::Round);
    c.set_line_cap(cairo::LineCap::Round);

    // Far ridge, then the face below the route
    line(0.10);
    c.set_line_width(1.2);
    for (i, p) in [(0.0, 0.70), (0.12, 0.52), (0.20, 0.60), (0.36, 0.30), (0.45, 0.40), (0.60, 0.16), (0.68, 0.24)].map(at).iter().enumerate() {
        if i == 0 {
            c.move_to(p.0, p.1)
        } else {
            c.line_to(p.0, p.1)
        }
    }
    let _ = c.stroke();
    c.move_to(0.0, h);
    pts.iter().for_each(|p| c.line_to(p.0, p.1));
    c.line_to(w, 0.62 * h);
    c.line_to(w, h);
    c.close_path();
    line(0.035);
    let _ = c.fill();
    line(0.30);
    c.set_line_width(1.6);
    c.move_to(0.0, h - 10.0);
    pts.iter().for_each(|p| c.line_to(p.0, p.1));
    c.line_to(w, 0.62 * h);
    let _ = c.stroke();

    // As far as you've come: whole camps, then part of the way to the next
    let part: Vec<f64> = CAMPS.iter().map(|(id, _)| g.reached(id)).collect();
    let full = part.iter().take_while(|p| **p >= 1.0).count();
    let progress = full as f64 + part.get(full).copied().unwrap_or(0.0);
    let steps = shown * (BENDS.len() + 1) as f64;
    let mut here = pts[0];
    if steps > 0.0 {
        green();
        c.set_line_width(3.2);
        c.move_to(pts[0].0, pts[0].1);
        for i in 0..pts.len() - 1 {
            let t = (steps - i as f64).clamp(0.0, 1.0);
            if t <= 0.0 {
                break;
            }
            here = (pts[i].0 + (pts[i + 1].0 - pts[i].0) * t, pts[i].1 + (pts[i + 1].1 - pts[i].1) * t);
            c.line_to(here.0, here.1);
        }
        let _ = c.stroke();
    }

    let label = |text: &str, x: f64, y: f64, bright: bool| {
        let l = area.create_pango_layout(Some(text));
        let mut f = area.pango_context().font_description().unwrap_or_default();
        f.set_absolute_size(12.5 * f64::from(gtk::pango::SCALE));
        f.set_weight(if bright { gtk::pango::Weight::Bold } else { gtk::pango::Weight::Normal });
        l.set_font_description(Some(&f));
        let (tw, _) = l.pixel_size();
        line(if bright { 0.95 } else { 0.62 });
        c.move_to((x - f64::from(tw) / 2.0).clamp(4.0, (w - f64::from(tw) - 4.0).max(4.0)), y);
        pangocairo::functions::show_layout(c, &l);
        c.new_path();
    };
    // Each camp is the start of its stretch; the flag is RHCA.
    for (i, (_, name)) in CAMPS.iter().enumerate() {
        let (x, y) = at(SPOTS[i]);
        c.arc(x, y, 5.5, 0.0, std::f64::consts::TAU);
        c.set_source_rgb(0.05, 0.06, 0.08);
        let _ = c.fill_preserve();
        if i < full || (i == full && progress > 0.0) {
            green()
        } else {
            line(0.6)
        }
        c.set_line_width(2.4);
        let _ = c.stroke();
        label(name, x + 16.0, y + 12.0, i == full);
    }
    let (x, y) = at(SPOTS[4]);
    let top = g.done("rhca-el");
    line(0.8);
    c.set_line_width(2.0);
    c.move_to(x, y);
    c.line_to(x, y - 26.0);
    let _ = c.stroke();
    if top {
        green()
    } else {
        line(0.55)
    }
    c.move_to(x, y - 26.0);
    c.line_to(x + 20.0, y - 20.0);
    c.line_to(x, y - 13.0);
    c.close_path();
    let _ = if top { c.fill() } else { c.stroke() };
    label("RHCA", if x + 66.0 < w { x + 44.0 } else { x - 24.0 }, y - 28.0, top);

    // You
    c.new_path();
    green();
    c.arc(here.0, here.1, 7.0, 0.0, std::f64::consts::TAU);
    let _ = c.fill();
    if pulse > 0.0 {
        c.set_source_rgba(0.29, 0.87, 0.50, 0.55 * (1.0 - pulse));
        c.set_line_width(2.0);
        c.arc(here.0, here.1, 7.0 + 13.0 * pulse, 0.0, std::f64::consts::TAU);
        let _ = c.stroke();
    }
}
