WARNING: This project is considered to be in a 
"stable" state, meaning that it is considered 
good for daily use. New features are planned 
but they will be considered experiments.


Sol
===
Sol is a very experimental system to enable 
organization and archival of south indian 
percussion pieces.

Syntax is largely based off my own extended 
notation system. For the most part, 
the entire engine has been written generally 
to be used as a library. There is a composable 
pipeline system, but the API is neither
 robust nor well-defined.

This project aims to only provide a REPL and an interpreter 
for composition and archival purposes. As part of this 
package, a units crate is also being developed to support the 
calculation backend.

Originally, an LLM was used to refactor and do some 
grunt work; As of 11-25-2026, all LLM-assisted code 
has been removed and replaced with human-written code. 
From now on, all contributions (if any) must be only 
written by a human and not an agent or large language 
model.
