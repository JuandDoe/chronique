//! Un serveur web minuscule, pour montrer la carte en direct dans le navigateur de cette machine.
//!
//! Il ne connaît pas le monde : chaque demande part vers la boucle de jeu, qui seule y touche et répond.
//!
//! Repères : `ouvrir()` sert la carte en direct, et `Jeu`, dans `main.rs`, lui répond ; `montrer()` sert un grand monde fini, que `grand/explorer.rs` raconte.

use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::sync::mpsc::{channel, Sender};
use std::time::Duration;

const PORTS: std::ops::Range<u16> = 8010..8030;

#[derive(Debug, PartialEq)]
pub enum Question {
    Page,
    /// Ce qui s'est passé après cette date, et après ce nombre d'événements.
    Suite(i32, usize),
    Ordre(String),
}

pub struct Demande {
    pub question: Question,
    pub reponse: Sender<String>,
}

/// Le premier port libre. N'écoute que cette machine.
fn ecouter() -> Option<(TcpListener, u16)> {
    let ecoute = PORTS.into_iter().find_map(|p| TcpListener::bind((Ipv4Addr::LOCALHOST, p)).ok())?;
    let port = ecoute.local_addr().ok()?.port();
    Some((ecoute, port))
}

/// Ouvre le premier port libre et rend son numéro.
pub fn ouvrir<T: From<Demande> + Send + 'static>(tx: Sender<T>) -> Option<u16> {
    let (ecoute, port) = ecouter()?;
    std::thread::spawn(move || {
        for c in ecoute.incoming().flatten() {
            let tx = tx.clone();
            std::thread::spawn(move || servir(c, port, tx));
        }
    });
    Some(port)
}

/// Ce que la page demande : un chemin, et ce qui suit le point d'interrogation.
pub struct Adresse { pub chemin: String, options: Vec<(String, String)> }
impl Adresse {
    pub fn option(&self, cle: &str) -> Option<&str> { self.options.iter().find(|o| o.0 == cle).map(|o| o.1.as_str()) }
    pub fn nombre<N: std::str::FromStr>(&self, cle: &str) -> Option<N> { self.option(cle)?.parse().ok() }
    pub fn lire(a: &str) -> Adresse {
        let (chemin, options) = a.split_once('?').unwrap_or((a, ""));
        Adresse { chemin: chemin.into(), options: options.split('&').filter_map(|o| o.split_once('=')).map(|(k, v)| (k.into(), dechiffrer(v))).collect() }
    }
}
/// « %C3%A9 » redevient « é ».
fn dechiffrer(s: &str) -> String {
    let b = s.as_bytes();
    let (mut o, mut i) = (vec![], 0);
    while i < b.len() {
        let hexa = |k: usize| b.get(k).and_then(|c| (*c as char).to_digit(16));
        match (b[i], hexa(i + 1), hexa(i + 2)) {
            (b'%', Some(x), Some(y)) => { o.push((x * 16 + y) as u8); i += 3; }
            (b'+', ..) => { o.push(b' '); i += 1; }
            (c, ..) => { o.push(c); i += 1; }
        }
    }
    String::from_utf8_lossy(&o).into_owned()
}
pub type Envoi = (&'static str, Vec<u8>);

/// Montre un monde fini : rien n'y bouge plus, chaque demande peut donc être servie à part. Rend le numéro du port.
pub fn montrer(f: impl Fn(&Adresse) -> Option<Envoi> + Send + Sync + 'static) -> Option<u16> {
    let (ecoute, port) = ecouter()?;
    let f = std::sync::Arc::new(f);
    std::thread::spawn(move || {
        for mut c in ecoute.incoming().flatten() {
            let f = f.clone();
            std::thread::spawn(move || {
                let _ = c.set_read_timeout(Some(Duration::from_secs(5)));
                let _ = c.set_write_timeout(Some(Duration::from_secs(60)));
                let r = lire(&mut c).ok_or("400 Bad Request").and_then(|(tete, _)| {
                    let adresse = chez_nous(&tete, port)?;
                    // Une demande qui se passe mal ne doit pas fermer la page.
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(&adresse))).unwrap_or(None).ok_or("404 Not Found")
                });
                let (code, genre, corps) = match r { Ok((genre, corps)) => ("200 OK", genre, corps), Err(code) => (code, "text/plain", vec![]) };
                let _ = write!(c, "HTTP/1.1 {code}\r\nContent-Type: {genre}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n", corps.len());
                let _ = c.write_all(&corps);
            });
        }
    });
    Some(port)
}
/// Un site visité dans le même navigateur ne doit pas lire ce monde.
fn chez_nous(tete: &str, port: u16) -> Result<Adresse, &'static str> {
    let hote = entete(tete, "host").unwrap_or_default();
    if hote != format!("localhost:{port}") && hote != format!("127.0.0.1:{port}") { return Err("403 Forbidden"); }
    let mut mots = tete.split_whitespace();
    if mots.next() != Some("GET") { return Err("405 Method Not Allowed"); }
    Ok(Adresse::lire(mots.next().unwrap_or("/")))
}

fn servir<T: From<Demande>>(mut c: TcpStream, port: u16, tx: Sender<T>) {
    let _ = c.set_read_timeout(Some(Duration::from_secs(5)));
    let _ = c.set_write_timeout(Some(Duration::from_secs(20)));
    let (code, genre, corps) = match lire(&mut c).ok_or("400 Bad Request").and_then(|(tete, corps)| comprendre(&tete, &corps, port)) {
        Err(code) => (code, "text/plain", String::new()),
        Ok(question) => {
            let genre = if question == Question::Page { "text/html" } else { "application/json" };
            let (reponse, rx) = channel();
            match tx.send(Demande { question, reponse }.into()).ok().and_then(|()| rx.recv().ok()) {
                Some(t) => ("200 OK", genre, t),
                None => ("503 Service Unavailable", "text/plain", String::new()),
            }
        }
    };
    let _ = write!(c, "HTTP/1.1 {code}\r\nContent-Type: {genre}; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n{corps}", corps.len());
}

fn lire(c: &mut TcpStream) -> Option<(String, String)> {
    let mut v = vec![];
    let mut bloc = [0; 2048];
    loop {
        if let Some(i) = v.windows(4).position(|x| x == b"\r\n\r\n") {
            let tete = String::from_utf8(v[..i].to_vec()).ok()?;
            let n: usize = entete(&tete, "content-length").map_or(Some(0), |x| x.parse().ok())?;
            if n > 100 { return None; }
            if v.len() >= i + 4 + n { return Some((tete, String::from_utf8(v[i + 4..i + 4 + n].to_vec()).ok()?)); }
        }
        let n = c.read(&mut bloc).ok()?;
        if n == 0 || v.len() > 16_384 { return None; }
        v.extend(&bloc[..n]);
    }
}

fn entete<'a>(tete: &'a str, nom: &str) -> Option<&'a str> {
    tete.lines().skip(1).filter_map(|l| l.split_once(':')).find(|(k, _)| k.eq_ignore_ascii_case(nom)).map(|(_, v)| v.trim())
}

fn comprendre(tete: &str, corps: &str, port: u16) -> Result<Question, &'static str> {
    // Un site visité dans le même navigateur ne doit ni lire ce monde, ni lui donner d'ordre.
    let hote = entete(tete, "host").unwrap_or_default();
    if hote != format!("localhost:{port}") && hote != format!("127.0.0.1:{port}") { return Err("403 Forbidden"); }
    let mut mots = tete.split_whitespace();
    let (methode, adresse) = (mots.next().unwrap_or_default(), mots.next().unwrap_or_default());
    let (chemin, options) = adresse.split_once('?').unwrap_or((adresse, ""));
    let nombre = |cle: &str| options.split('&').find_map(|o| o.strip_prefix(cle)?.strip_prefix('=')?.parse::<i64>().ok());
    match (methode, chemin) {
        ("GET", "/") => Ok(Question::Page),
        ("GET", "/suite") => match (nombre("depuis").and_then(|x| x.try_into().ok()), nombre("evts").and_then(|x| x.try_into().ok())) {
            (Some(d), Some(n)) => Ok(Question::Suite(d, n)),
            _ => Err("400 Bad Request"),
        },
        ("POST", "/ordre") if entete(tete, "x-chronique").is_some() => Ok(Question::Ordre(corps.into())),
        ("POST", "/ordre") => Err("403 Forbidden"),
        _ => Err("404 Not Found"),
    }
}
