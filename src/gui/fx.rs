// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! Movement: confetti for the big moments, and numbers that count up. All of it stays
//! still when the desktop's "reduce animation" setting is on.
use gtk::glib;
use gtk::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

pub fn motion() -> bool {
    gtk::Settings::default().is_none_or(|s| s.is_gtk_enable_animations())
}

struct Bit {
    x: f64,
    y: f64,
    dx: f64,
    dy: f64,
    turn: f64,
    spin: f64,
    size: f64,
    color: (f64, f64, f64),
    born: i64,
}

pub struct Fx {
    pub area: gtk::DrawingArea,
    bits: Rc<RefCell<Vec<Bit>>>,
    seed: Cell<u64>,
    running: Rc<Cell<bool>>,
}

const LIFE: f64 = 2_600_000.0;

impl Fx {
    pub fn new() -> Fx {
        let area = gtk::DrawingArea::builder().can_target(false).can_focus(false).hexpand(true).vexpand(true).build();
        area.set_accessible_role(gtk::AccessibleRole::Presentation);
        let bits: Rc<RefCell<Vec<Bit>>> = Rc::default();
        let b = bits.clone();
        area.set_draw_func(move |a, c, _, _| {
            let now = a.frame_clock().map_or(0, |f| f.frame_time());
            for p in b.borrow().iter() {
                let age = (now - p.born) as f64 / LIFE;
                c.save().ok();
                c.translate(p.x, p.y);
                c.rotate(p.turn);
                c.set_source_rgba(p.color.0, p.color.1, p.color.2, (1.0 - age * age).clamp(0.0, 1.0));
                c.rectangle(-p.size / 2.0, -p.size / 4.0, p.size, p.size / 2.0);
                let _ = c.fill();
                c.restore().ok();
            }
        });
        Fx { area, bits, seed: Cell::new(0x5eed), running: Rc::default() }
    }

    fn roll(&self) -> f64 {
        let mut z = self.seed.get().wrapping_add(0x9E37_79B9_7F4A_7C15);
        self.seed.set(z);
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) % 10_000) as f64 / 10_000.0
    }

    /// Confetti from the top of the window. `much` is 1 for a nice moment, 2 for a big one.
    pub fn burst(&self, much: u32) {
        if !motion() {
            return;
        }
        let (w, now) = (f64::from(self.area.width().max(300)), self.area.frame_clock().map_or(0, |f| f.frame_time()));
        let colors = [(0.29, 0.87, 0.50), (0.89, 0.90, 0.93), (0.29, 0.87, 0.50), (0.95, 0.70, 0.36)];
        for _ in 0..70 * much {
            let from = w * (0.2 + 0.6 * self.roll());
            self.bits.borrow_mut().push(Bit {
                x: from,
                y: -10.0 - 60.0 * self.roll(),
                dx: (self.roll() - 0.5) * 420.0,
                dy: 120.0 + 260.0 * self.roll(),
                turn: self.roll() * std::f64::consts::TAU,
                spin: (self.roll() - 0.5) * 12.0,
                size: 7.0 + 7.0 * self.roll(),
                color: colors[(self.roll() * 3.99) as usize],
                born: now,
            });
        }
        if self.running.replace(true) {
            return;
        }
        let (bits, running, last) = (self.bits.clone(), self.running.clone(), Cell::new(now));
        self.area.add_tick_callback(move |a, clock| {
            let now = clock.frame_time();
            let dt = ((now - last.replace(now)) as f64 / 1_000_000.0).clamp(0.0, 0.05);
            let h = f64::from(a.height());
            bits.borrow_mut().retain_mut(|p| {
                p.dy += 520.0 * dt;
                p.dx *= 1.0 - 0.9 * dt;
                p.x += p.dx * dt;
                p.y += p.dy * dt;
                p.turn += p.spin * dt;
                p.y < h + 20.0 && ((now - p.born) as f64) < LIFE
            });
            a.queue_draw();
            if bits.borrow().is_empty() {
                running.set(false);
                glib::ControlFlow::Break
            } else {
                glib::ControlFlow::Continue
            }
        });
    }
}

/// Runs `show` with values gliding from `from` to `to`, ending exactly on `to`.
pub fn count(on: &impl IsA<gtk::Widget>, from: f64, to: f64, show: impl Fn(f64) + 'static) {
    if !motion() || (from - to).abs() < 0.5 {
        return show(to);
    }
    show(from);
    let start = Cell::new(0i64);
    on.add_tick_callback(move |_, clock| {
        if start.get() == 0 {
            start.set(clock.frame_time());
        }
        let t = ((clock.frame_time() - start.get()) as f64 / 900_000.0).min(1.0);
        show(from + (to - from) * (1.0 - (1.0 - t).powi(3)));
        if t >= 1.0 {
            glib::ControlFlow::Break
        } else {
            glib::ControlFlow::Continue
        }
    });
}
