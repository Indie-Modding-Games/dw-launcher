use dwe_launcher::expansions::ExpansionStore;
use dwe_launcher::extras::{self, Outcome};

use super::super::*;
use super::sync::{installed, noise, species_files, Files, Package, World, GAME};

const MAPS: &str = "own_maps";
const PLACES: &str = "own_places";

fn pack(id: &str, needs: &str, seed: u8) -> Files {
    let manifest = format!("id: {id}\nversion: 0.1.0\nlayer: mods\nname: {id}\ndependencies:\n- id: game\n  min_version: 0.1.0\n{needs}");
    vec![
        (format!("{id}/pack.yaml"), manifest.into_bytes()),
        (format!("{id}/map/own/shore/day.webp"), noise(seed, 600_000)),
        (format!("{id}/map/own/shore/shore.lua"), vec![seed]),
    ]
}

/// Maps that need the places that come with them.
fn maps(seed: u8) -> Package {
    let mut files = pack(MAPS, "- id: own_places\n  min_version: 0.1.0\n", seed);
    files.extend(pack(PLACES, "", seed));
    files.extend(species_files("own.pebble", "one").into_iter().map(|(name, data)| (format!("{PLACES}/species/{name}"), data)));
    Package { id: MAPS, kind: "expansion", files, min_game: GAME, needs: &[], packs: &[MAPS, PLACES] }
}

impl World {
    fn store(&self) -> ExpansionStore {
        ExpansionStore::new(&self.data).with_parts(extras::parts(&self.data))
    }

    fn seed_of(&self, id: &str) -> Option<u8> {
        fs::read(self.data.join("expansions").join(id).join("map/own/shore/shore.lua")).ok().map(|bytes| bytes[0])
    }

    fn on(&self) -> Vec<String> {
        self.store().mounted().iter().map(|folder| folder.file_name().unwrap().to_string_lossy().into_owned()).collect()
    }
}

#[tokio::test]
async fn an_expansion_comes_on_as_one_row_and_stays_as_the_player_leaves_it() {
    let Some(world) = World::new() else { return };
    world.publish("1.0.0", &[maps(1)]);
    assert_eq!(world.sync().await.unwrap(), installed(&[MAPS]));
    world.assert_clean();
    assert_eq!(world.on(), [PLACES, MAPS], "on, over what it needs");
    let listed = world.store().list("en");
    assert_eq!(listed.iter().map(|one| (one.id.as_str(), one.includes.clone())).collect::<Vec<_>>(), [(MAPS, vec![PLACES.to_string()])]);

    world.store().set_enabled(MAPS, false).unwrap();
    assert!(world.on().is_empty());
    world.publish("1.1.0", &[maps(2)]);
    assert_eq!(world.sync().await.unwrap(), installed(&[MAPS]));
    assert_eq!((world.seed_of(MAPS), world.seed_of(PLACES)), (Some(2), Some(2)));
    assert!(world.on().is_empty(), "updated, still off");
}

#[tokio::test]
async fn a_removed_expansion_is_not_downloaded_until_it_is_asked_for() {
    let Some(world) = World::new() else { return };
    world.publish("1.0.0", &[maps(1)]);
    world.sync().await.unwrap();
    world.store().remove(MAPS).unwrap();
    assert_eq!((world.seed_of(MAPS), world.seed_of(PLACES)), (None, None));
    assert!(extras::has_removed(&world.data));
    world.publish("1.1.0", &[maps(2)]);
    let (outcome, told) = world.sync_as(GAME, false).await;
    assert_eq!((outcome.unwrap(), told), (Outcome::default(), vec![]), "nothing downloaded");

    extras::forget_removed(&world.data).unwrap();
    assert!(!extras::has_removed(&world.data));
    assert_eq!(world.sync().await.unwrap(), installed(&[MAPS]));
    assert_eq!((world.seed_of(MAPS), world.on().len()), (Some(2), 2));
}

#[tokio::test]
async fn an_expansion_the_player_installed_is_left_as_it_is() {
    let Some(world) = World::new() else { return };
    let by_hand = |id: &str| {
        let folder = world.data.join("expansions").join(id);
        fs::create_dir_all(folder.join("map/own/shore")).unwrap();
        fs::write(folder.join("pack.yaml"), format!("id: {id}\nversion: 0.1.0\nlayer: mods\n")).unwrap();
        fs::write(folder.join("map/own/shore/shore.lua"), [9]).unwrap();
    };
    by_hand(PLACES);
    world.publish("1.0.0", &[maps(1)]);
    assert_eq!(world.sync().await.unwrap(), installed(&[MAPS]));
    assert_eq!((world.seed_of(MAPS), world.seed_of(PLACES)), (Some(1), Some(9)));
    assert_eq!(world.on(), [PLACES, MAPS], "it needs the player's");
    assert_eq!(world.store().list("en").len(), 2, "the player's own keeps its row");

    world.store().remove(MAPS).unwrap();
    by_hand(MAPS);
    world.publish("1.1.0", &[maps(2)]);
    let (outcome, told) = world.sync_as(GAME, false).await;
    assert_eq!((outcome.unwrap(), told), (Outcome::default(), vec![]), "nothing downloaded");
    assert_eq!((world.seed_of(MAPS), world.seed_of(PLACES)), (Some(9), Some(9)));
}

#[tokio::test]
async fn a_package_with_anything_else_inside_is_refused() {
    let Some(world) = World::new() else { return };
    let mut odd = maps(1);
    odd.files.push(("other_pack/pack.yaml".into(), b"id: other_pack\n".to_vec()));
    world.publish("1.0.0", &[odd]);
    assert_eq!(world.sync().await.unwrap(), Outcome::default());
    assert!(!world.data.join("expansions").join(MAPS).exists() && world.on().is_empty());
}
