//! Give ordinary operations a method spelling while retaining their free functions.

struct Playlist {
    name: String,
    tracks: Vec<String>,
}

#[ergonomics::method]
fn add(playlist: &mut Playlist, title: impl Into<String>) -> usize {
    playlist.tracks.push(title.into());
    playlist.tracks.len()
}

#[ergonomics::method(name = named_track)]
fn find_track<'playlist>(playlist: &'playlist Playlist, name: &str) -> Option<&'playlist str> {
    playlist
        .tracks
        .iter()
        .find(|title| title.as_str() == name)
        .map(String::as_str)
}

#[ergonomics::method]
fn finish(playlist: Playlist) -> (String, Vec<String>) {
    (playlist.name, playlist.tracks)
}

fn main() {
    let mut playlist = Playlist {
        name: "Late-night coding".into(),
        tracks: Vec::new(),
    };

    assert_eq!(playlist.add("First pass"), 1);
    assert_eq!(add(&mut playlist, String::from("Second wind")), 2);
    let selected = {
        let query = String::from("First pass");
        playlist.named_track(&query).unwrap()
    };
    assert!(std::ptr::eq(
        selected,
        find_track(&playlist, "First pass").unwrap(),
    ));

    let (name, tracks) = playlist.finish();
    assert_eq!(tracks, ["First pass", "Second wind"]);
    println!("{name}: {} tracks", tracks.len());
}
