use super::*;

#[test]
fn scene_table_matches_the_core_scene_list() {
    let app: Vec<_> = SCENE_TABLE.iter().map(|(n, _)| *n).collect();
    let core: Vec<_> = split_core::scenes::SCENES.iter().map(|(n, _)| *n).collect();
    assert_eq!(app, core);
}
