//! One imported trait supplies related operations on a standard collection.

mod playlists {
    #[ergonomics::extension(pub PlaylistExt)]
    impl Vec<String> {
        fn add_track(&mut self, title: impl Into<String>) {
            self.push(title.into());
        }

        fn named_track<'playlist>(&'playlist self, name: &str) -> Option<&'playlist str> {
            self.iter()
                .find(|title| title.as_str() == name)
                .map(String::as_str)
        }

        fn into_numbered(self) -> Vec<(usize, String)> {
            self.into_iter()
                .enumerate()
                .map(|(index, title)| (index + 1, title))
                .collect()
        }
    }
}

use playlists::PlaylistExt;

fn main() {
    let mut tracks = vec![String::from("First pass")];
    tracks.add_track("Second wind");

    let selected = {
        let query = String::from("First pass");
        tracks.named_track(&query).unwrap()
    };
    assert!(std::ptr::eq(selected, tracks[0].as_str()));
    assert_eq!(PlaylistExt::named_track(&tracks, "missing"), None);

    let numbered = tracks.into_numbered();
    assert_eq!(numbered[0], (1, String::from("First pass")));
    assert_eq!(numbered[1], (2, String::from("Second wind")));
    for (number, title) in numbered {
        println!("{number}. {title}");
    }
}
