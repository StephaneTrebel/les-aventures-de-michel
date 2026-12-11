use bevy::prelude::*;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, States)]
pub enum AppState {
    // Startup state, origin of EVERYTHING !
    #[default]
    Startup,

    // Assets loading
    SpriteLoadStart,
    SpriteLoadInProgress,
    CreateSpriteAtlas,

    // Initialization/Saved game loading starts here !
    GenerateMap,
    DrawMap,

    DrawUI,

    DrawNonMapTiles,

    // Game running
    InGame,
}

impl AppState {
    pub fn next(self) -> Self {
        let next_state = match self {
            Self::Startup => Self::SpriteLoadStart,
            Self::SpriteLoadStart => Self::SpriteLoadInProgress,
            Self::SpriteLoadInProgress => Self::CreateSpriteAtlas,
            Self::CreateSpriteAtlas => Self::GenerateMap,
            Self::GenerateMap => Self::DrawMap,
            Self::DrawMap => Self::DrawUI,
            Self::DrawUI => Self::DrawNonMapTiles,
            _ => Self::InGame,
        };
        debug!("Next State is:{next_state:?}");
        next_state
    }
}
