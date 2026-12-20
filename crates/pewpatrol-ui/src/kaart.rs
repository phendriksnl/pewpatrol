//! Kaart: PDOK-tegels (luchtfoto/BRT) met lagen voor velden, markers, spelers (met spoor) en noodmeldingen.

use crate::velden::Veld;
use egui::{Align2, Color32, FontId, Mesh, Pos2, Shape, Stroke};
use pewpatrol_api::CotNotice;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use walkers::sources::{Attribution, TileSource};
use walkers::{lon_lat, MapMemory, Plugin, Position, Projector, TileId};

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, Debug)]
pub enum Bron {
    #[default]
    Luchtfoto,
    Kaart,
}

pub struct Pdok(pub Bron);

impl TileSource for Pdok {
    fn tile_url(&self, t: TileId) -> String {
        match self.0 {
            Bron::Luchtfoto => format!("https://service.pdok.nl/hwh/luchtfotorgb/wmts/v1_0/Actueel_orthoHR/EPSG:3857/{}/{}/{}.jpeg", t.zoom, t.x, t.y),
            Bron::Kaart => format!("https://service.pdok.nl/brt/achtergrondkaart/wmts/v2_0/standaard/EPSG:3857/{}/{}/{}.png", t.zoom, t.x, t.y),
        }
    }
    fn attribution(&self) -> Attribution {
        Attribution { text: "Kadaster / PDOK · velden: OSM (ODbL)", url: "https://www.pdok.nl", logo_light: None, logo_dark: None }
    }
    fn max_zoom(&self) -> u8 {
        match self.0 {
            Bron::Luchtfoto => 21,
            Bron::Kaart => 19,
        }
    }
}

/// ATAK-teamkleuren.
pub fn team_kleur(team: &str) -> Color32 {
    match team.to_lowercase().as_str() {
        "white" => Color32::from_rgb(240, 240, 240),
        "yellow" => Color32::from_rgb(250, 220, 40),
        "orange" => Color32::from_rgb(255, 150, 30),
        "magenta" => Color32::from_rgb(240, 60, 220),
        "red" | "rood" => Color32::from_rgb(235, 50, 50),
        "maroon" => Color32::from_rgb(150, 30, 50),
        "purple" => Color32::from_rgb(150, 80, 220),
        "dark blue" => Color32::from_rgb(40, 60, 200),
        "blue" | "blauw" => Color32::from_rgb(60, 130, 255),
        "cyan" => Color32::from_rgb(40, 220, 230),
        "teal" => Color32::from_rgb(30, 160, 150),
        "green" | "groen" => Color32::from_rgb(60, 200, 80),
        "dark green" => Color32::from_rgb(30, 120, 50),
        "brown" => Color32::from_rgb(140, 90, 50),
        _ => Color32::from_rgb(200, 200, 200),
    }
}

/// Kant uit het CoT-type (`a-f-…` vriend, `a-h-…` vijand, …).
pub fn kant(cot_type: &str) -> Option<char> {
    let mut d = cot_type.split('-');
    (d.next()? == "a").then_some(())?;
    d.next()?.chars().next()
}

pub fn kant_kleur(k: Option<char>) -> Color32 {
    match k {
        Some('f') | Some('a') => Color32::from_rgb(70, 150, 255),
        Some('h') | Some('s') | Some('j') | Some('k') => Color32::from_rgb(240, 50, 50),
        Some('n') => Color32::from_rgb(60, 200, 90),
        Some('u') | Some('p') => Color32::from_rgb(250, 220, 40),
        _ => Color32::from_rgb(250, 160, 40),
    }
}

fn label(p: &egui::Painter, pos: Pos2, t: &str, k: Color32) {
    let f = FontId::proportional(12.0);
    p.text(pos + egui::vec2(1.0, 1.0), Align2::LEFT_CENTER, t, f.clone(), Color32::from_black_alpha(220));
    p.text(pos, Align2::LEFT_CENTER, t, f, k);
}

fn vlak(p: &egui::Painter, pts: &[Pos2], vul: Color32) {
    let data: Vec<f64> = pts.iter().flat_map(|q| [q.x as f64, q.y as f64]).collect();
    let Ok(tri) = earcutr::earcut(&data, &[], 2) else { return };
    let mut mesh = Mesh::default();
    for q in pts {
        mesh.colored_vertex(*q, vul);
    }
    mesh.indices = tri.into_iter().map(|i| i as u32).collect();
    p.add(Shape::mesh(mesh));
}

pub fn is_speler(c: &CotNotice) -> bool {
    c.cot_type.starts_with("a-") && c.team.is_some()
}

pub struct Lagen<'a> {
    pub units: &'a HashMap<String, CotNotice>,
    pub sporen: &'a HashMap<String, Vec<[f64; 2]>>,
    pub velden: &'a [Veld],
    pub toon_velden: bool,
    pub toon_sporen: bool,
    pub nu: String,
    pub tijd: f64,
    pub gekozen: Option<String>,
    pub klik: &'a mut Option<String>,
    pub rechts: &'a mut Option<Position>,
}

impl Plugin for Lagen<'_> {
    fn run(self: Box<Self>, ui: &mut egui::Ui, response: &egui::Response, projector: &Projector, mem: &MapMemory) {
        let painter = ui.painter().clone();
        let p = |lat: f64, lon: f64| projector.project(lon_lat(lon, lat)).to_pos2();
        let mut raak: Option<(f32, String)> = None;
        let muis = response.hover_pos();
        let mut kandidaat = |pos: Pos2, uid: &str| {
            if let Some(m) = muis {
                let d = m.distance(pos);
                if d < 14.0 && raak.as_ref().is_none_or(|(bd, _)| d < *bd) {
                    raak = Some((d, uid.to_string()));
                }
            }
        };

        if self.toon_velden {
            let zoom = mem.zoom();
            for v in self.velden {
                if !v.vlak.is_empty() && zoom > 12.0 {
                    let pts: Vec<Pos2> = v.vlak.iter().map(|c| p(c[1], c[0])).collect();
                    vlak(&painter, &pts, Color32::from_rgba_unmultiplied(255, 200, 0, 25));
                    painter.add(Shape::closed_line(pts, Stroke::new(2.0, Color32::from_rgb(255, 200, 0))));
                }
                let c = p(v.lat, v.lon);
                let k = if v.actief() { Color32::from_rgb(255, 200, 0) } else { Color32::GRAY };
                painter.circle(c, 4.0, k, Stroke::new(1.0, Color32::BLACK));
                if zoom > 9.0 {
                    label(&painter, c + egui::vec2(7.0, 0.0), &v.naam, k);
                }
            }
        }

        let stale = |c: &CotNotice| !c.stale.is_empty() && c.stale < self.nu;
        // markers (geen spelers, geen chat)
        for c in self.units.values().filter(|c| !is_speler(c) && c.chat.is_none() && c.emergency.is_none() && (c.lat != 0.0 || c.lon != 0.0)) {
            let pos = p(c.lat, c.lon);
            let k = kant_kleur(kant(&c.cot_type));
            let s = Stroke::new(1.5, Color32::BLACK);
            match kant(&c.cot_type) {
                Some('h') => {
                    let d = 8.0;
                    painter.add(Shape::convex_polygon(vec![pos + egui::vec2(0.0, -d), pos + egui::vec2(d, 0.0), pos + egui::vec2(0.0, d), pos + egui::vec2(-d, 0.0)], k, s));
                }
                Some('f') => {
                    painter.rect(egui::Rect::from_center_size(pos, egui::vec2(16.0, 11.0)), 1.0, k, s, egui::StrokeKind::Middle);
                }
                _ => {
                    painter.circle(pos, 6.0, k, s);
                }
            }
            if let Some(n) = &c.callsign {
                label(&painter, pos + egui::vec2(11.0, 0.0), n, if stale(c) { Color32::GRAY } else { k });
            }
            kandidaat(pos, &c.uid);
        }
        // spelers
        for c in self.units.values().filter(|c| is_speler(c)) {
            let k = team_kleur(c.team.as_deref().unwrap_or(""));
            let oud = stale(c);
            if self.toon_sporen {
                if let Some(sp) = self.sporen.get(&c.uid).filter(|s| s.len() > 1) {
                    painter.add(Shape::line(sp.iter().map(|q| p(q[1], q[0])).collect(), Stroke::new(2.0, k.gamma_multiply(0.55))));
                }
            }
            let pos = p(c.lat, c.lon);
            let kleur = if oud { Color32::from_gray(120) } else { k };
            if let Some(koers) = c.course {
                let r = (koers as f32).to_radians();
                let punt = pos + egui::vec2(r.sin(), -r.cos()) * 16.0;
                painter.line_segment([pos, punt], Stroke::new(3.0, Color32::BLACK));
                painter.line_segment([pos, punt], Stroke::new(1.8, kleur));
            }
            let gekozen = self.gekozen.as_deref() == Some(&c.uid);
            painter.circle(pos, if gekozen { 9.0 } else { 7.0 }, kleur, Stroke::new(if gekozen { 3.0 } else { 2.0 }, Color32::WHITE));
            label(&painter, pos + egui::vec2(11.0, -1.0), c.callsign.as_deref().unwrap_or("?"), if oud { Color32::GRAY } else { Color32::WHITE });
            kandidaat(pos, &c.uid);
        }
        // noodmeldingen: pulserende ring
        for c in self.units.values().filter(|c| c.emergency.as_ref().is_some_and(|e| !e.1) && !stale(c)) {
            let pos = p(c.lat, c.lon);
            let f = (self.tijd * 2.0).fract() as f32;
            painter.circle_stroke(pos, 12.0 + 28.0 * f, Stroke::new(3.0, Color32::from_rgb(255, 40, 40).gamma_multiply(1.0 - f)));
            let wat = c.emergency.as_ref().map(|e| e.0.as_str()).unwrap_or("nood");
            label(&painter, pos + egui::vec2(14.0, 14.0), &format!("⚠ {wat} {}", c.callsign.as_deref().unwrap_or("")), Color32::from_rgb(255, 90, 90));
            ui.ctx().request_repaint();
        }
        if response.clicked() {
            *self.klik = raak.map(|r| r.1);
        }
        if response.secondary_clicked() {
            if let Some(m) = response.interact_pointer_pos() {
                *self.rechts = Some(projector.unproject(m.to_vec2()));
            }
        }
    }
}

pub fn positie(lat: f64, lon: f64) -> Position {
    lon_lat(lon, lat)
}
