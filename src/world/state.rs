//! Stato del quartiere: controllo, valore, difesa (docs/05-game-design.md §3).
//!
//! Funzioni pure: ogni cambio restituisce un nuovo stato, senza effetti collaterali.

use serde::{Deserialize, Serialize};

/// Chi controlla il quartiere. `Gang` porta l'id della gang (le gang arrivano in M2).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub enum Controller {
    Nobody,
    Player,
    Gang(String),
}

/// Stato di un quartiere. `value` e `defense` sono `u32`: i valori negativi non sono rappresentabili.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct DistrictState {
    pub controller: Controller,
    /// Rendita potenziale.
    pub value: u32,
    /// Uomini e strutture.
    pub defense: u32,
}

/// Come cambia il controllo di un quartiere (docs/05-game-design.md §3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlChange {
    /// Conquista: il quartiere passa al nuovo controllore.
    Conquest,
    /// Negoziazione: il quartiere passa al nuovo controllore.
    Negotiation,
    /// Abbandono: il quartiere torna senza controllore, indipendentemente dal nuovo controllore richiesto.
    Abandonment,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StateError {
    /// Conquista o negoziazione verso `Controller::Nobody`: non ha senso, si usa `Abandonment`.
    NoTargetController,
}

/// Applica un cambio di controllo e restituisce il nuovo stato. Valore e difesa restano invariati.
pub fn transfer_control(
    state: &DistrictState,
    to: Controller,
    change: ControlChange,
) -> Result<DistrictState, StateError> {
    let controller = match change {
        ControlChange::Conquest | ControlChange::Negotiation => {
            if to == Controller::Nobody {
                return Err(StateError::NoTargetController);
            }
            to
        }
        ControlChange::Abandonment => Controller::Nobody,
    };
    Ok(DistrictState {
        controller,
        ..state.clone()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn neutral() -> DistrictState {
        DistrictState {
            controller: Controller::Nobody,
            value: 40,
            defense: 3,
        }
    }

    #[test]
    fn conquest_sets_controller_and_keeps_value_and_defense() {
        let s = transfer_control(&neutral(), Controller::Player, ControlChange::Conquest).unwrap();
        assert_eq!(s.controller, Controller::Player);
        assert_eq!(s.value, 40);
        assert_eq!(s.defense, 3);
    }

    #[test]
    fn negotiation_hands_over_to_gang() {
        let to = Controller::Gang("gang_rossa".into());
        let s = transfer_control(&neutral(), to.clone(), ControlChange::Negotiation).unwrap();
        assert_eq!(s.controller, to);
    }

    #[test]
    fn abandonment_clears_controller() {
        let owned = DistrictState {
            controller: Controller::Player,
            ..neutral()
        };
        let s = transfer_control(&owned, Controller::Player, ControlChange::Abandonment).unwrap();
        assert_eq!(s.controller, Controller::Nobody);
        assert_eq!(s.value, 40);
    }

    #[test]
    fn conquest_towards_nobody_is_rejected() {
        let r = transfer_control(&neutral(), Controller::Nobody, ControlChange::Conquest);
        assert_eq!(r, Err(StateError::NoTargetController));
    }

    #[test]
    fn negative_value_is_rejected_when_parsing() {
        let src = "(controller: Nobody, value: -1, defense: 0)";
        assert!(ron::from_str::<DistrictState>(src).is_err());
    }
}
