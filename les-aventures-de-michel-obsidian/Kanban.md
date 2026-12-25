---

id: Kanban
aliases: []
tags: []
kanban-plugin: board

---

## BL_Gameplay

- [ ] [[Add a second unit (maybe a military one)]]
- [ ] [[Add an enemy AI]]
- [ ] [[identify_actionable_units]]
- [ ] [[Create an Ocean Unit (boat)]]
- [ ] [[multiplayer]]
- [ ] [[Enqueue several movements at once (during several turns) that will be automatically performed at every turn end]]
- [ ] [[Add variable MovementPoints alterations for some tiles (Marshes, Hills, etc.)]]
- [ ] [[Define Terrain Layer Hierarchy]]
- [ ] [[reset_the_map]]
- [ ] [[present the option of loading an existing game, or starting a new one]]
- [ ] [[Propose multiple (but fixed) save slots]]


## BL_Candy

- [ ] [[add_cutscenes]]
- [ ] [[Define Z-index rules]]
- [ ] [[Handle Camera Panning through Drag&Drop]]
- [ ] [[use_wave_function_collapse_for_map_generation]]
- [ ] [[refactor_sprite_loading]]
- [ ] [[custom_unit_animation_speed]]


## BL_Tech

- [ ] [[Forgejo permacodeur.fr]]
- [ ] [[publish_on_steam]]
- [ ] [[add_settings_menu]]
- [ ] [[build_WASM]]
- [ ] [[add_an_input_abstraction]]
- [ ] [[define_a_keyboard_layout]]
- [ ] [[android_build]]
- [ ] [[ios_build]]


## In Progress

- [ ] [[fog_of_war]]
- [ ] [[Add a Dissolve shader when Michel build a Village]]


## Done

**Complete**
- [x] [[migrate_to_mise-en-place]]
- [x] [[pipeline_build]]
- [x] [[save_and_load_state]]
- [x] [[migrate_to_Bevy_0.20]]
- [x] [[animate_unit_movement]]
- [x] [[remove_fps_counter_for_release_builds]]
- [x] [[handle_log_level_for_release_builds]]
- [x] [[build_releases]]
- [x] [[main_menu]]
- [x] [[BUG - Ending a turn must replenish all MovementPoints]]
- [x] [[Handle Unit Speed]]
- [x] [[Turn-by-turn system]]
- [x] [[Bevy 0.19 migration]]
- [x] [[Decide what to do with the camera]]
- [x] [[Fix Sprite Tile Selection]]
- [x] [[Add terrain movement constraints]]
- [x] [[Refactor RealCoordinates]]
- [x] [[Move Settler]]
- [x] [[Add a Winning screen]]
	- Triggered when a village is built by the player
	- "Yay !"
	- And then exit (errocode=0)
	#phase1
- [x] [[Add a Village sprite]]
	- Displayed on the map when created
	#phase1
- [x] [[Add a playable unit]]
	- Can "act" (create a village)
	#phase1
- [x] [[Generate Map]]
	#phase0
- [x] [[Display Map]]
	#phase0
- [x] [[Display Selector on tiles]]
	#phase0


***

## Archive

- [ ] Gérer les variantes (les "coins" etc.) des tuiles qui en ont (plaines,
	  déserts, forets, etc.) dans chacune des couches (Layers)
- [x] Gérer le lien (draw_call) entre la génération de la Map (qui sera une ressource, donc) et les SpritexxxxxAtlas (un seul Atlas ?)

%% kanban:settings
```
{"kanban-plugin":"board","list-collapse":[true,false,false,false,true],"metadata-keys":[{"metadataKey":"description","label":"Description","shouldHideLabel":false,"containsMarkdown":false}],"move-tags":true,"tag-action":"kanban","tag-colors":[{"tagKey":"#phase","color":"rgba(236, 250, 137, 1)","backgroundColor":""}],"new-card-insertion-method":"append","full-list-lane-width":false}
```
%%