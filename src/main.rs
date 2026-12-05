#![windows_subsystem = "windows"]

use eframe::egui::{self, pos2, vec2, Align, Align2, Color32, Event, FontFamily, FontId, Key, Layout, Rect, RichText, Sense, Stroke, StrokeKind};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

/// 10 000 décimales, calculées par deux formules de Machin indépendantes qui donnent le même résultat.
const PI: &str = include_str!("pi.txt");

const FOND: Color32 = Color32::from_rgb(0xFC, 0xFD, 0xFF);
const ENCRE: Color32 = Color32::from_rgb(0x0F, 0x3A, 0x90);
const FAUX: Color32 = Color32::from_rgb(0xC2, 0x18, 0x1D);
const AIDE: Color32 = Color32::from_rgb(0x19, 0x70, 0x37);
const LIGNE: Color32 = Color32::from_rgb(0xBA, 0xD5, 0xE9);
const MARGE: Color32 = Color32::from_rgb(0xE4, 0x5D, 0x58);
const GRIS: Color32 = Color32::from_rgb(0x3A, 0x3A, 0x3A);
const SURVOL: Color32 = Color32::from_rgb(0xEC, 0xF2, 0xFB);
const APPUI: Color32 = Color32::from_rgb(0xD9, 0xE5, 0xF6);
/// côté d'un carreau de la feuille, en points
const C: f32 = 20.0;
/// la marge rouge occupe 2 carreaux
const MARGE_CARREAUX: usize = 2;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Marque {
    Juste,
    Faux,
    Aide,
}

struct Partie {
    marques: Vec<Marque>,
    erreurs: usize,
    record: usize,
    message: String,
}

impl Partie {
    fn new(record: usize) -> Self {
        Partie { marques: Vec::new(), erreurs: 0, record, message: String::new() }
    }

    fn recommencer(&mut self) {
        *self = Partie::new(self.record);
    }

    /// `None` = indice. Renvoie vrai quand le record (décimales sans faute depuis le début) vient de monter.
    fn jouer(&mut self, chiffre: Option<u8>) -> bool {
        let pos = self.marques.len();
        let Some(&octet) = PI.as_bytes().get(pos) else { return false };
        let bon = octet - b'0';
        let rang = if pos == 0 { "1re".to_string() } else { format!("{}e", pos + 1) };
        let marque = match chiffre {
            Some(c) if c == bon => Marque::Juste,
            Some(c) => {
                self.message = format!("Raté\u{a0}: la {rang} décimale est {bon}, pas {c}.");
                Marque::Faux
            }
            None => {
                self.message = format!("La {rang} décimale est {bon}.");
                Marque::Aide
            }
        };
        if marque == Marque::Juste {
            self.message.clear();
        } else {
            self.erreurs += 1;
        }
        self.marques.push(marque);
        if self.marques.len() == PI.len() {
            self.message = "Les 10\u{202f}000 décimales sont tapées.".into();
        }
        if self.erreurs == 0 && self.marques.len() > self.record {
            self.record = self.marques.len();
            return true;
        }
        false
    }
}

/// Place chaque chiffre tapé sur la feuille : (colonne, ligne) en carreaux.
/// « 3, » occupe les 2 carreaux après la marge ; les groupes de 10 ne sont jamais coupés et sont séparés d'un carreau.
fn positions(n: usize, colonnes: usize) -> Vec<(usize, usize)> {
    let colonnes = colonnes.max(MARGE_CARREAUX + 12);
    let (mut col, mut ligne) = (MARGE_CARREAUX + 2, 0);
    let mut v = Vec::with_capacity(n);
    for i in 0..n {
        if i % 10 == 0 && i > 0 {
            if col + 1 + 10 > colonnes {
                ligne += 1;
                col = MARGE_CARREAUX;
            } else {
                col += 1;
            }
        } else if i == 0 && col + 10 > colonnes {
            ligne += 1;
            col = MARGE_CARREAUX;
        }
        v.push((col, ligne));
        col += 1;
    }
    v
}

fn fichier_record() -> Option<PathBuf> {
    let base = std::env::var_os("APPDATA").or_else(|| std::env::var_os("HOME"))?;
    Some(PathBuf::from(base).join("Rond").join("record.txt"))
}

struct Capture {
    chemin: PathBuf,
    image: u32,
    finie: Arc<AtomicBool>,
}

struct App {
    partie: Partie,
    fichier: Option<PathBuf>,
    capture: Option<Capture>,
}

impl App {
    fn new(cc: &eframe::CreationContext, capture: Option<Capture>) -> Self {
        let mut polices = egui::FontDefinitions::default();
        let repli = polices.families[&FontFamily::Proportional].clone();
        // police manuscrite de Windows lue sur place (elle n'est pas redistribuable) ; à défaut, la police d'egui
        for (nom, fichier) in [("main", "segoepr.ttf"), ("main-gras", "segoeprb.ttf")] {
            let chemin = PathBuf::from(std::env::var_os("WINDIR").unwrap_or_else(|| "C:\\Windows".into())).join("Fonts").join(fichier);
            if let Ok(octets) = std::fs::read(chemin) {
                polices.font_data.insert(nom.into(), Arc::new(egui::FontData::from_owned(octets)));
            }
        }
        let famille = |nom: &str| -> Vec<String> {
            let mut f: Vec<String> = polices.font_data.contains_key(nom).then(|| nom.to_string()).into_iter().collect();
            f.extend(repli.iter().cloned());
            f
        };
        let (normale, grasse) = (famille("main"), famille("main-gras"));
        polices.families.insert(FontFamily::Proportional, normale);
        polices.families.insert(FontFamily::Name("gras".into()), grasse);
        cc.egui_ctx.set_fonts(polices);

        cc.egui_ctx.set_theme(egui::ThemePreference::Light);
        cc.egui_ctx.all_styles_mut(|style| {
            let v = &mut style.visuals;
            *v = egui::Visuals::light();
            v.override_text_color = Some(ENCRE);
            v.panel_fill = FOND;
            v.window_fill = FOND;
            v.selection.bg_fill = ENCRE;
            v.selection.stroke = Stroke::new(1.0, FOND);
            for (w, fond, bord) in [(&mut v.widgets.inactive, FOND, 1.5), (&mut v.widgets.hovered, SURVOL, 2.5), (&mut v.widgets.active, APPUI, 2.5)] {
                w.bg_fill = fond;
                w.weak_bg_fill = fond;
                w.bg_stroke = Stroke::new(bord, ENCRE);
                w.fg_stroke = Stroke::new(1.5, ENCRE);
                w.corner_radius = 4.into();
                w.expansion = 0.0;
            }
            style.animation_time = 0.0;
            style.spacing.button_padding = vec2(16.0, 6.0);
        });

        let fichier = if capture.is_some() { None } else { fichier_record() };
        let record = fichier.as_ref().and_then(|f| std::fs::read_to_string(f).ok()).and_then(|t| t.trim().parse().ok()).unwrap_or(0);
        App { partie: Partie::new(record), fichier, capture }
    }

    fn jouer(&mut self, chiffre: Option<u8>) {
        if self.partie.jouer(chiffre) {
            if let Some(f) = &self.fichier {
                let _ = f.parent().map(std::fs::create_dir_all);
                let _ = std::fs::write(f, self.partie.record.to_string());
            }
        }
    }

    fn entete(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(34.0, 36.0), Sense::hover());
            logo(ui.painter(), rect);
            ui.add_space(6.0);
            ui.label(RichText::new("Rond").size(24.0).family(FontFamily::Name("gras".into())));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let b = egui::Button::new(RichText::new("Recommencer").size(17.0)).corner_radius(8).min_size(vec2(0.0, 44.0));
                if ui.add(b).clicked() {
                    self.partie.recommencer();
                }
            });
        });
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            let gras = FontFamily::Name("gras".into());
            for (nom, n) in [("Décimale", self.partie.marques.len()), ("Erreurs", self.partie.erreurs), ("Record", self.partie.record)] {
                ui.label(RichText::new(nom).size(15.0).color(GRIS));
                ui.label(RichText::new(n.to_string()).size(15.0).color(GRIS).family(gras.clone()));
                ui.add_space(10.0);
            }
        });
        ui.add_space(8.0);
    }

    fn feuille(&self, ui: &mut egui::Ui, hauteur: f32) {
        let cadre = ui.available_rect_before_wrap().with_max_y(ui.cursor().top() + hauteur);
        egui::ScrollArea::vertical().max_height(hauteur).auto_shrink(false).stick_to_bottom(true).show(ui, |ui| {
            let largeur = ui.available_width();
            let colonnes = (largeur / C) as usize;
            let places = positions(self.partie.marques.len(), colonnes);
            let lignes = places.last().map_or(1, |p| p.1 + 1);
            let haut = (C + lignes as f32 * 2.0 * C + C).max(hauteur);
            let (rect, _) = ui.allocate_exact_size(vec2(largeur, haut), Sense::hover());
            let p = ui.painter();
            let vue = ui.clip_rect().intersect(rect);
            let trait_ = Stroke::new(1.0, LIGNE);
            let mut x = rect.left();
            while x <= rect.right() {
                p.vline(x + 0.5, vue.y_range(), trait_);
                x += C;
            }
            let mut y = rect.top() + ((vue.top() - rect.top()) / C).floor() * C;
            while y <= vue.bottom() {
                p.hline(rect.x_range(), y + 0.5, trait_);
                y += C;
            }
            p.vline(rect.left() + 2.0 * C - 2.0, vue.y_range(), Stroke::new(2.0, MARGE));

            let case = |col: usize, ligne: usize| Rect::from_min_size(pos2(rect.left() + col as f32 * C, rect.top() + C + ligne as f32 * 2.0 * C), vec2(C, C));
            let police = FontId::proportional(17.0);
            let debut = case(MARGE_CARREAUX, 0).union(case(MARGE_CARREAUX + 1, 0));
            p.text(debut.center(), Align2::CENTER_CENTER, "3,", police.clone(), ENCRE);
            for (i, &(col, ligne)) in places.iter().enumerate() {
                let r = case(col, ligne);
                if !vue.intersects(r) {
                    continue;
                }
                let (couleur, souligne) = match self.partie.marques[i] {
                    Marque::Juste => (ENCRE, false),
                    Marque::Faux => (FAUX, true),
                    Marque::Aide => (AIDE, false),
                };
                p.text(r.center(), Align2::CENTER_CENTER, &PI[i..i + 1], police.clone(), couleur);
                if souligne {
                    p.hline(r.x_range().shrink(4.0), r.bottom() - 1.0, Stroke::new(2.0, FAUX));
                }
            }
            let apres = places.last().map_or(debut.right(), |&(c, l)| case(c, l).right()) + 1.0;
            let ligne = places.last().map_or(0, |p| p.1);
            let r = case(0, ligne);
            p.vline(apres, r.y_range().shrink(2.0), Stroke::new(1.5, ENCRE));
        });
        ui.painter().rect_stroke(cadre, 0.0, Stroke::new(1.0, LIGNE), StrokeKind::Outside);
    }

    fn pave(&mut self, ui: &mut egui::Ui) {
        let ecart = 8.0;
        let l = ((ui.available_width() - 2.0 * ecart) / 3.0).floor();
        let touche = |ui: &mut egui::Ui, texte: &str, largeur: f32, taille: f32| {
            ui.add_sized([largeur, 60.0], egui::Button::new(RichText::new(texte).size(taille)))
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .clicked()
        };
        ui.spacing_mut().item_spacing = vec2(ecart, ecart);
        for rang in [[1, 2, 3], [4, 5, 6], [7, 8, 9]] {
            ui.horizontal(|ui| {
                for c in rang {
                    if touche(ui, &c.to_string(), l, 26.0) {
                        self.jouer(Some(c));
                    }
                }
            });
        }
        ui.horizontal(|ui| {
            if touche(ui, "Indice", l, 17.0) {
                self.jouer(None);
            }
            if touche(ui, "0", 2.0 * l + ecart, 26.0) {
                self.jouer(Some(0));
            }
        });
    }
}

/// Le logo : un R dont la boucle porte un rond plein, un trait sous le pied (dessiné sur 56 × 60).
fn logo(p: &egui::Painter, rect: Rect) {
    let s = rect.height() / 60.0;
    let pt = |x: f32, y: f32| rect.min + vec2(x, y) * s;
    let trait_ = Stroke::new(4.0 * s, ENCRE);
    let jambe = vec![pt(46.0, 56.0), pt(26.0, 36.0)];
    let mut boucle = vec![pt(8.0, 56.0), pt(8.0, 4.0), pt(28.0, 4.0)];
    for i in 1..=16 {
        let a = -std::f32::consts::FRAC_PI_2 + std::f32::consts::PI * i as f32 / 16.0;
        boucle.push(pt(28.0 + 16.0 * a.cos(), 20.0 + 16.0 * a.sin()));
    }
    boucle.push(pt(8.0, 36.0));
    let base = vec![pt(8.0, 56.0), pt(44.0, 56.0)];
    for ligne in [jambe, boucle, base] {
        // bouts arrondis comme stroke-linecap="round" du SVG
        p.circle_filled(ligne[0], 2.0 * s, ENCRE);
        p.circle_filled(ligne[ligne.len() - 1], 2.0 * s, ENCRE);
        p.add(egui::Shape::line(ligne, trait_));
    }
    p.circle_filled(pt(25.0, 20.0), 6.0 * s, ENCRE);
}

fn chiffre(k: Key) -> Option<u8> {
    let touches = [Key::Num0, Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5, Key::Num6, Key::Num7, Key::Num8, Key::Num9];
    touches.iter().position(|&t| t == k).map(|i| i as u8)
}

impl eframe::App for App {
    fn raw_input_hook(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) {
        let Some(cap) = &mut self.capture else { return };
        cap.image += 1;
        if cap.image == 3 {
            // même saisie que les captures de la page web : 40 justes, 1 faute, 9 justes, 1 indice
            let saisie = "1415926535897932384626433832795028841971".to_string() + "5" + "93993751";
            for c in saisie.bytes() {
                let k = [Key::Num0, Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5, Key::Num6, Key::Num7, Key::Num8, Key::Num9][(c - b'0') as usize];
                raw.events.push(Event::Key { key: k, physical_key: Some(k), pressed: true, repeat: false, modifiers: Default::default() });
                raw.events.push(Event::Key { key: k, physical_key: Some(k), pressed: false, repeat: false, modifiers: Default::default() });
            }
            raw.events.push(Event::Text("?".into()));
        }
        if cap.image == 12 {
            let (chemin, finie) = (cap.chemin.clone(), cap.finie.clone());
            ctx.request_screenshot(move |img| {
                let _ = image::save_buffer(&chemin, img.as_raw(), img.size[0] as u32, img.size[1] as u32, image::ColorType::Rgba8);
                finie.store(true, Ordering::SeqCst);
            });
        }
        if cap.finie.load(Ordering::SeqCst) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        ctx.request_repaint();
    }

    fn ui(&mut self, root: &mut egui::Ui, _: &mut eframe::Frame) {
        let ctx = root.ctx().clone();
        for e in ctx.input(|i| i.events.clone()) {
            match e {
                // touche physique : sur un clavier AZERTY, la rangée du haut donne & é " sans Maj
                Event::Key { key, physical_key, pressed: true, repeat: false, modifiers } if !modifiers.ctrl && !modifiers.alt && !modifiers.command => {
                    if let Some(c) = chiffre(physical_key.unwrap_or(key)) {
                        self.jouer(Some(c));
                    }
                }
                Event::Text(t) if t == "?" => self.jouer(None),
                _ => {}
            }
        }

        let large = root.available_width() >= 760.0;
        let marge = egui::Margin::same(if large { 24 } else { 16 });
        let cadre = egui::Frame::new().fill(FOND).inner_margin(marge);
        if large {
            egui::Panel::right("pave").exact_size(320.0).resizable(false).show_separator_line(false).frame(cadre).show(root, |ui| {
                ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                    ui.with_layout(Layout::top_down(Align::Min), |ui| {
                        let h = 4.0 * 60.0 + 3.0 * 8.0;
                        ui.add_space(ui.available_height() - h);
                        self.pave(ui);
                    });
                });
            });
        } else {
            egui::Panel::bottom("pave").resizable(false).show_separator_line(false).frame(cadre).show(root, |ui| self.pave(ui));
        }
        egui::CentralPanel::default().frame(cadre).show(root, |ui| {
            self.entete(ui);
            let hauteur = (ui.available_height() - 40.0).max(3.0 * C);
            self.feuille(ui, hauteur);
            ui.add_space(10.0);
            ui.label(RichText::new(&self.partie.message).size(16.0).color(FAUX));
        });
    }
}

fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().collect();
    // --capture <fichier.png> <largeur> <hauteur> : tape une partie d'essai, enregistre une capture et ferme
    let capture = (args.get(1).map(String::as_str) == Some("--capture")).then(|| Capture { chemin: args[2].clone().into(), image: 0, finie: Arc::new(AtomicBool::new(false)) });
    let taille = match &capture {
        Some(_) => [args[3].parse().unwrap_or(1000.0), args[4].parse().unwrap_or(700.0)],
        None => [1000.0, 700.0],
    };
    let mut viewport = egui::ViewportBuilder::default().with_inner_size(taille).with_min_inner_size([380.0, 600.0]).with_title("Rond");
    if let Ok(icone) = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon256.png")) {
        viewport = viewport.with_icon(icone);
    }
    let opts = eframe::NativeOptions { viewport, ..Default::default() };
    eframe::run_native("Rond", opts, Box::new(move |cc| Ok(Box::new(App::new(cc, capture)))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decimales() {
        assert_eq!(PI.len(), 10_000);
        assert!(PI.starts_with("14159265358979323846"));
        assert_eq!(&PI[761..767], "999999");
    }

    #[test]
    fn partie() {
        let mut p = Partie::new(3);
        for c in [1, 4, 1, 5] {
            p.jouer(Some(c));
        }
        assert_eq!((p.marques.len(), p.erreurs, p.record), (4, 0, 4));
        p.jouer(Some(1));
        assert_eq!(p.message, "Raté\u{a0}: la 5e décimale est 9, pas 1.");
        p.jouer(None);
        assert_eq!(p.message, "La 6e décimale est 2.");
        p.jouer(Some(6));
        assert_eq!((p.marques.len(), p.erreurs, p.record, p.message.as_str()), (7, 2, 4, ""));
        assert_eq!(p.marques[4..], [Marque::Faux, Marque::Aide, Marque::Juste]);
        p.recommencer();
        assert_eq!((p.marques.len(), p.erreurs, p.record), (0, 0, 4));
        p.jouer(Some(9));
        assert_eq!(p.message, "Raté\u{a0}: la 1re décimale est 1, pas 9.");
    }

    #[test]
    fn fin() {
        let mut p = Partie::new(0);
        for b in PI.bytes() {
            p.jouer(Some(b - b'0'));
        }
        assert_eq!((p.record, p.message.as_str()), (10_000, "Les 10\u{202f}000 décimales sont tapées."));
        assert!(!p.jouer(Some(1)));
        assert_eq!(p.marques.len(), 10_000);
    }

    #[test]
    fn groupes_jamais_coupes() {
        let pl = positions(35, 2 + 2 + 10 + 1 + 10);
        assert_eq!(pl[0], (4, 0));
        assert_eq!(pl[10], (15, 0));
        assert_eq!(pl[20], (2, 1));
        for g in pl.chunks(10) {
            assert!(g.iter().all(|p| p.1 == g[0].1));
        }
    }
}
