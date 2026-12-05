#![windows_subsystem = "windows"]

use eframe::egui::{self, pos2, vec2, Align, Align2, Color32, Event, FontFamily, FontId, Key, Layout, Rect, RichText, Sense, Stroke, StrokeKind};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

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
const C: f32 = 20.0;
const MARGE_CARREAUX: usize = 2;
const TOUCHE: f32 = 60.0;
const ECART: f32 = 8.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Marque {
    Juste,
    Faux,
    Aide,
}

impl Marque {
    fn lettre(self) -> char {
        match self {
            Marque::Juste => 'j',
            Marque::Faux => 'f',
            Marque::Aide => 'a',
        }
    }
}

#[derive(Debug)]
struct Partie {
    debut: usize,
    marques: Vec<Marque>,
    erreurs: usize,
    record: usize,
    message: String,
}

impl Partie {
    fn new(record: usize) -> Self {
        Partie { debut: 0, marques: Vec::new(), erreurs: 0, record, message: String::new() }
    }

    fn commencer(&mut self, debut: usize) {
        *self = Partie { debut: debut.min(PI.len() - 1), ..Partie::new(self.record) };
    }

    fn recommencer(&mut self) {
        self.commencer(self.debut);
    }

    fn position(&self) -> usize {
        self.debut + self.marques.len()
    }

    fn jouer(&mut self, chiffre: Option<u8>) -> bool {
        let pos = self.position();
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
        if self.position() == PI.len() {
            self.message = "Les 10\u{202f}000 décimales sont tapées.".into();
        }
        if self.debut == 0 && self.erreurs == 0 && self.marques.len() > self.record {
            self.record = self.marques.len();
            return true;
        }
        false
    }

    fn sauver(&self) -> String {
        format!("{}\n{}\n{}\n", self.record, self.debut, self.marques.iter().map(|m| m.lettre()).collect::<String>())
    }

    fn lire(texte: &str) -> Partie {
        let mut lignes = texte.lines();
        let record = lignes.next().and_then(|l| l.trim().parse().ok()).unwrap_or(0usize).min(PI.len());
        let mut p = Partie::new(record);
        let debut = lignes.next().and_then(|l| l.trim().parse().ok()).unwrap_or(0usize);
        let marques: Option<Vec<Marque>> = lignes.next().unwrap_or("").trim().chars().map(|c| [Marque::Juste, Marque::Faux, Marque::Aide].into_iter().find(|m| m.lettre() == c)).collect();
        if let Some(marques) = marques.filter(|m| debut < PI.len() && debut + m.len() <= PI.len()) {
            p.debut = debut;
            p.erreurs = marques.iter().filter(|&&m| m != Marque::Juste).count();
            p.marques = marques;
        }
        p
    }
}

fn positions(debut: usize, n: usize, colonnes: usize) -> Vec<(usize, usize)> {
    let colonnes = colonnes.max(MARGE_CARREAUX + 12);
    let (mut col, mut ligne) = (MARGE_CARREAUX + 2, 0);
    let mut v = Vec::with_capacity(n);
    for i in 0..n {
        let rang = (debut + i) % 10;
        if i == 0 || rang == 0 {
            let espace = usize::from(i > 0);
            if col + espace + (10 - rang) > colonnes {
                ligne += 1;
                col = MARGE_CARREAUX;
            } else {
                col += espace;
            }
        }
        v.push((col, ligne));
        col += 1;
    }
    v
}

fn fichier_etat() -> Option<PathBuf> {
    let env = |k: &str| std::env::var_os(k).map(PathBuf::from);
    let base = if cfg!(windows) {
        env("APPDATA")?
    } else if cfg!(target_os = "macos") {
        env("HOME")?.join("Library").join("Application Support")
    } else {
        env("XDG_DATA_HOME").or_else(|| env("HOME").map(|h| h.join(".local").join("share")))?
    };
    Some(base.join("Rond").join("etat.txt"))
}

fn police(candidats: &[PathBuf]) -> Option<Vec<u8>> {
    candidats.iter().find_map(|c| std::fs::read(c).ok())
}

struct Capture {
    chemin: PathBuf,
    debut: usize,
    image: u32,
    finie: Arc<AtomicBool>,
}

struct App {
    partie: Partie,
    fichier: Option<PathBuf>,
    champ: String,
    capture: Option<Capture>,
}

impl App {
    fn new(cc: &eframe::CreationContext, capture: Option<Capture>) -> Self {
        let mut polices = egui::FontDefinitions::default();
        let repli = polices.families[&FontFamily::Proportional].clone();
        let fonts = PathBuf::from(std::env::var_os("WINDIR").unwrap_or_else(|| "C:\\Windows".into())).join("Fonts");
        let bradley = PathBuf::from("/System/Library/Fonts/Supplemental/Bradley Hand Bold.ttf");
        for (nom, candidats) in [("main", [fonts.join("segoepr.ttf"), bradley.clone()]), ("main-gras", [fonts.join("segoeprb.ttf"), bradley])] {
            if let Some(octets) = police(&candidats) {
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
            v.extreme_bg_color = FOND;
            v.text_cursor.stroke = Stroke::new(2.0, ENCRE);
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

        let fichier = if capture.is_some() { None } else { fichier_etat() };
        let texte = fichier.as_ref().and_then(|f| std::fs::read_to_string(f).or_else(|_| std::fs::read_to_string(f.with_file_name("record.txt"))).ok());
        let mut partie = texte.map_or_else(|| Partie::new(0), |t| Partie::lire(&t));
        if let Some(cap) = &capture {
            partie.commencer(cap.debut);
        }
        let champ = (partie.debut + 1).to_string();
        App { partie, fichier, champ, capture }
    }

    fn sauver(&self) {
        if let Some(f) = &self.fichier {
            let _ = f.parent().map(std::fs::create_dir_all);
            let _ = std::fs::write(f, self.partie.sauver());
        }
    }

    fn jouer(&mut self, chiffre: Option<u8>) {
        self.partie.jouer(chiffre);
        self.sauver();
    }

    fn aller(&mut self) {
        match self.champ.trim().parse::<usize>() {
            Ok(n) if (1..=PI.len()).contains(&n) => {
                self.partie.commencer(n - 1);
                self.sauver();
            }
            _ => self.partie.message = "Saisis un nombre entre 1 et 10\u{202f}000.".into(),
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
                    self.sauver();
                }
            });
        });
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            let gras = FontFamily::Name("gras".into());
            for (nom, n) in [("Décimale", self.partie.position()), ("Erreurs", self.partie.erreurs), ("Record", self.partie.record)] {
                ui.label(RichText::new(nom).size(15.0).color(GRIS));
                ui.label(RichText::new(n.to_string()).size(15.0).color(GRIS).family(gras.clone()));
                ui.add_space(10.0);
            }
        });
        ui.add_space(8.0);
    }

    fn feuille(&self, ui: &mut egui::Ui, hauteur: f32) {
        let cadre = ui.available_rect_before_wrap().with_max_y(ui.cursor().top() + hauteur);
        let debut = self.partie.debut;
        egui::ScrollArea::vertical().max_height(hauteur).auto_shrink(false).stick_to_bottom(true).show(ui, |ui| {
            let largeur = ui.available_width();
            let places = positions(debut, self.partie.marques.len(), (largeur / C) as usize);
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
            let tete = case(MARGE_CARREAUX, 0).union(case(MARGE_CARREAUX + 1, 0));
            p.text(tete.center(), Align2::CENTER_CENTER, if debut == 0 { "3," } else { "…" }, police.clone(), ENCRE);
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
                p.text(r.center(), Align2::CENTER_CENTER, &PI[debut + i..debut + i + 1], police.clone(), couleur);
                if souligne {
                    p.hline(r.x_range().shrink(4.0), r.bottom() - 1.0, Stroke::new(2.0, FAUX));
                }
            }
            let apres = places.last().map_or(tete.right(), |&(c, l)| case(c, l).right()) + 1.0;
            let r = case(0, places.last().map_or(0, |p| p.1));
            p.vline(apres, r.y_range().shrink(2.0), Stroke::new(1.5, ENCRE));
        });
        ui.painter().rect_stroke(cadre, 0.0, Stroke::new(1.0, LIGNE), StrokeKind::Outside);
    }

    fn depart(&mut self, ui: &mut egui::Ui) {
        let l = ((ui.available_width() - 2.0 * ECART) / 3.0).floor();
        ui.spacing_mut().item_spacing = vec2(ECART, 6.0);
        ui.label(RichText::new("Commencer à la décimale").size(15.0).color(GRIS));
        ui.horizontal(|ui| {
            let champ = egui::TextEdit::singleline(&mut self.champ).font(FontId::proportional(20.0)).align(Align2::CENTER_CENTER).char_limit(5).margin(vec2(8.0, 8.0));
            let r = ui.add_sized([l, 44.0], champ);
            let entree = r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
            let bouton = ui.add_sized([2.0 * l + ECART, 44.0], egui::Button::new(RichText::new("Commencer").size(17.0)));
            if entree || bouton.clicked() {
                self.aller();
            }
        });
    }

    fn pave(&mut self, ui: &mut egui::Ui) {
        let l = ((ui.available_width() - 2.0 * ECART) / 3.0).floor();
        let touche = |ui: &mut egui::Ui, texte: &str, largeur: f32, taille: f32| {
            ui.add_sized([largeur, TOUCHE], egui::Button::new(RichText::new(texte).size(taille))).on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
        };
        ui.spacing_mut().item_spacing = vec2(ECART, ECART);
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
            if touche(ui, "0", 2.0 * l + ECART, 26.0) {
                self.jouer(Some(0));
            }
        });
    }
}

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
        p.circle_filled(ligne[0], 2.0 * s, ENCRE);
        p.circle_filled(ligne[ligne.len() - 1], 2.0 * s, ENCRE);
        p.add(egui::Shape::line(ligne, trait_));
    }
    p.circle_filled(pt(25.0, 20.0), 6.0 * s, ENCRE);
}

const CHIFFRES: [Key; 10] = [Key::Num0, Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5, Key::Num6, Key::Num7, Key::Num8, Key::Num9];

fn chiffre(k: Key) -> Option<u8> {
    CHIFFRES.iter().position(|&t| t == k).map(|i| i as u8)
}

impl eframe::App for App {
    fn raw_input_hook(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) {
        let Some(cap) = &mut self.capture else { return };
        cap.image += 1;
        if cap.image == 3 {
            let justes = &PI[cap.debut..(cap.debut + 50).min(PI.len())];
            let saisie: Vec<Option<u8>> = justes.bytes().enumerate().map(|(i, b)| match i {
                40 => Some((b - b'0' + 9) % 10),
                49 => None,
                _ => Some(b - b'0'),
            }).collect();
            for c in saisie {
                match c {
                    Some(c) => {
                        let k = CHIFFRES[c as usize];
                        raw.events.push(Event::Key { key: k, physical_key: Some(k), pressed: true, repeat: false, modifiers: Default::default() });
                        raw.events.push(Event::Key { key: k, physical_key: Some(k), pressed: false, repeat: false, modifiers: Default::default() });
                    }
                    None => raw.events.push(Event::Text("?".into())),
                }
            }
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
        if !ctx.egui_wants_keyboard_input() {
            for e in ctx.input(|i| i.events.clone()) {
                match e {
                    Event::Key { key, physical_key, pressed: true, repeat: false, modifiers } if !modifiers.ctrl && !modifiers.alt && !modifiers.command => {
                        if let Some(c) = chiffre(physical_key.unwrap_or(key)) {
                            self.jouer(Some(c));
                        }
                    }
                    Event::Text(t) if t == "?" => self.jouer(None),
                    _ => {}
                }
            }
        }

        let large = root.available_width() >= 760.0;
        let marge = egui::Margin::same(if large { 24 } else { 16 });
        let cadre = egui::Frame::new().fill(FOND).inner_margin(marge);
        if large {
            egui::Panel::right("pave").exact_size(320.0).resizable(false).show_separator_line(false).frame(cadre).show(root, |ui| {
                self.depart(ui);
                ui.add_space((ui.available_height() - 4.0 * TOUCHE - 3.0 * ECART).max(ECART));
                self.pave(ui);
            });
        } else {
            egui::Panel::bottom("pave").resizable(false).show_separator_line(false).frame(cadre).show(root, |ui| {
                self.depart(ui);
                ui.add_space(12.0);
                self.pave(ui);
            });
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
    let capture = (args.get(1).map(String::as_str) == Some("--capture") && args.len() >= 5).then(|| Capture {
        chemin: args[2].clone().into(),
        debut: args.get(5).and_then(|d| d.parse::<usize>().ok()).map_or(0, |d| d.clamp(1, PI.len()) - 1),
        image: 0,
        finie: Arc::new(AtomicBool::new(false)),
    });
    let taille = match &capture {
        Some(_) => [args[3].parse().unwrap_or(1000.0), args[4].parse().unwrap_or(700.0)],
        None => [1000.0, 720.0],
    };
    let mut viewport = egui::ViewportBuilder::default().with_inner_size(taille).with_min_inner_size([380.0, 700.0]).with_title("Rond");
    if let Ok(icone) = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon256.png")) {
        viewport = viewport.with_icon(icone);
    }
    #[cfg(target_os = "macos")]
    let opts = eframe::NativeOptions { viewport, renderer: eframe::Renderer::Wgpu, ..Default::default() };
    #[cfg(not(target_os = "macos"))]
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
    fn depart_choisi() {
        let mut p = Partie::new(4);
        p.commencer(761);
        for _ in 0..6 {
            p.jouer(Some(9));
        }
        assert_eq!((p.position(), p.erreurs, p.record), (767, 0, 4));
        p.jouer(Some(0));
        assert_eq!(p.message, "Raté\u{a0}: la 768e décimale est 8, pas 0.");
        p.recommencer();
        assert_eq!((p.debut, p.position(), p.erreurs), (761, 761, 0));
        p.commencer(50_000);
        assert_eq!(p.debut, 9_999);
    }

    #[test]
    fn reprise() {
        let mut p = Partie::new(0);
        p.commencer(20);
        for c in [2, 6, 1] {
            p.jouer(Some(c));
        }
        p.jouer(None);
        let q = Partie::lire(&p.sauver());
        assert_eq!((q.record, q.debut, q.marques.clone(), q.erreurs), (0, 20, p.marques.clone(), 2));
        let abime = Partie::lire("12\n9999\njjx\n");
        assert_eq!((abime.record, abime.debut, abime.marques.len()), (12, 0, 0));
        let trop = Partie::lire("5\n9999\njj\n");
        assert_eq!((trop.debut, trop.marques.len()), (0, 0));
        assert_eq!(Partie::lire("").record, 0);
        assert_eq!(Partie::lire("20").record, 20);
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
        let pl = positions(0, 35, 2 + 2 + 10 + 1 + 10);
        assert_eq!(pl[0], (4, 0));
        assert_eq!(pl[10], (15, 0));
        assert_eq!(pl[20], (2, 1));
        for g in pl.chunks(10) {
            assert!(g.iter().all(|p| p.1 == g[0].1));
        }
        let decale = positions(7, 13, 2 + 2 + 10 + 1 + 10);
        assert_eq!(decale[0], (4, 0));
        assert_eq!(decale[3], (8, 0));
        assert!(decale[..3].iter().all(|p| p.1 == 0) && decale[3..].iter().all(|p| p.1 == 0));
    }
}
