#![deny(warnings)]
// The ka3005p command. ka3005p and psuctl are the same program (src/bin/run.rs);
// both are built, so scripts written for upstream ka3005p keep working.
mod run;

fn main() -> anyhow::Result<()> {
    run::run("ka3005p")
}
