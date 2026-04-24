# Geno Rust Command to State Copier

A highly opinionated generator for [Geno](https://github.com/jlyonsmith/geno) that generates `self` functions to update state structures from command structures.  State structures are expected to end with `State` (case sensitive) and command structures with `Cmd` (case sensitive). The generator will look for all fields in the state structure in the command structure.  You can ignore fields in the state stucture by marking them with a `#[readOnly]` attribute.
