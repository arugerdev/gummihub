use gummi_core::{ChangedMod, Comparison, Mod, ModId, ModReference, Reordered};

/// Mods that are not in the library can only be paired with others by their name.
pub fn compare(mods: &[Mod], before: &[ModReference], after: &[ModReference]) -> Comparison {
    let mut unpaired: Vec<Option<&ModReference>> = after.iter().map(Some).collect();
    let mut pairs: Vec<Option<usize>> = vec![None; before.len()];
    // Equal files first, so none is taken by another version of its mod.
    for exact in [true, false] {
        for (old, pair) in before.iter().zip(&mut pairs) {
            if pair.is_none() {
                let found = unpaired.iter().position(|new| {
                    new.is_some_and(|new| {
                        old.content.sha256 == new.content.sha256
                            || (!exact && same_mod(mods, old, new))
                    })
                });
                if let Some(index) = found {
                    unpaired[index] = None;
                    *pair = Some(index);
                }
            }
        }
    }

    let mut comparison = Comparison {
        only_after: unpaired.iter().flatten().map(|m| m.name.clone()).collect(),
        ..Comparison::default()
    };
    let mut common = Vec::new();
    for (old, pair) in before.iter().zip(pairs) {
        let Some(index) = pair else {
            comparison.only_before.push(old.name.clone());
            continue;
        };
        let new = &after[index];
        common.push((index, old.name.clone()));
        if old.content.sha256 != new.content.sha256 {
            comparison.changed.push(ChangedMod {
                name: old.name.clone(),
                file_before: old.file_name.clone(),
                file_after: new.file_name.clone(),
            });
        }
    }
    if !common.is_sorted_by_key(|(index, _)| *index) {
        let names = |list: &[(usize, String)]| list.iter().map(|(_, name)| name.clone()).collect();
        let before = names(&common);
        common.sort_by_key(|(index, _)| *index);
        comparison.order = Some(Reordered {
            before,
            after: names(&common),
        });
    }
    comparison
}

fn same_mod(mods: &[Mod], a: &ModReference, b: &ModReference) -> bool {
    match (owner(mods, a), owner(mods, b)) {
        (Some(a), Some(b)) => a == b,
        _ => a.name.to_lowercase() == b.name.to_lowercase(),
    }
}

fn owner(mods: &[Mod], reference: &ModReference) -> Option<ModId> {
    mods.iter()
        .find(|owner| {
            owner
                .versions
                .iter()
                .any(|version| version.content.sha256 == reference.content.sha256)
        })
        .map(|owner| owner.id)
}
