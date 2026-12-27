# The outputs

Every output of the flake is a row of this table, and the gate `outputs` refuses a flake and a table
that do not state the same thing. A row whose name contains `<crate>` is a row for every crate under
`crates`.

| Output | Kind | What it is |
|---|---|---|
| `<crate>` | check | the crate, built and tested |
| `coverage-<crate>` | check | the regions of the crate its tests reach |
| `gates` | check | every gate that judges the tree |
| `module` | check | the module of NixOS on a host, and the program with its config |
| `evglow` | package | the program `evglow` |
| `default` | package | the package `evglow` |
| `gates` | package | the program that judges the tree, the coverage and the message of a commit |
| `default` | shell | the dev shell `evglow` |
| `evglow` | module | the module of NixOS with the options `services.evglow` |
| `default` | module | the module `evglow` |
| `formatter` | formatter | the formatter of `nix fmt` |

A crate tagged `nostd` adds a row of its own, `compilation-web_assembly-<name of the crate>`.
