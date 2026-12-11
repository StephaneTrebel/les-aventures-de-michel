---
description: Save and Load Game "State"
---
# Content

## WHAT
We need to be able to save and load a game. The game "State" will ultimately comprise :

- The Map seed
- Units "State" (positions and remaining movement points)
- Turn count

## HOW

- Have a GameState dedicated Resource that will host all the saved data
    - Initialized at Startup
    - Reinitialized by Game Load action
    - Dumped into save file by Game Save action
- We need a save format (JSON ? Binary ? Something else ?) -> https://docs.rs/ron/latest/ron/
- We need a platform agnostic way of find save paths- > https://codeberg.org/dirs/dirs-rs

## WHEN

- In the Menu, buttons to save and load game state
- Saving or loading a game should give the Player some feedback before returning to the game

## To Do

- [x] Add a "Save" button in the Menu
- [x] Add a "Load" button in the Menu
- [x] Create `GameState` resource to store the data (init, update, overwrite by load, etc.)
- [x] Create `FeedbackText` resource to handle Player feedback ("game saved", "game loaded", etc.)
- [x] Saving State upon clicking "Save" button:
    - [x] Open the save file (always the same for now)
    - [x] Write game "State" (as defined in [[#WHAT]])
    - [x] Player feedback "The game has been saved"
- [x] Loading State upon clicking "Load" button:
    - [x] Open the save file (always the same for now)
    - [x] Read game "State" (as defined in [[#WHAT]])
    - [x] Update game "State" accordingly
    - [x] Player feedback "The game has been loaded"
- [x] Refactor into an abstraction/dedicated plugin
- [x] Mask feedback after 500ms to avoid clutter

## Lessons Learned/Next steps

- When starting a game, do not automatically start a new game: [[present the option of loading an existing game, or starting a new one]]
- Propose to name the saved/loaded file (File explorer ? See `dirs` crate) OR [[Propose multiple (but fixed) save slots]]
