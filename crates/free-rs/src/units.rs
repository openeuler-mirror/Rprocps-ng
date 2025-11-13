use crate::cli::Cli;

#[derive(Clone, Debug)]
pub enum Unit {
    Bytes,
    Kibi,
    Mebi,
    Gibi,
    Kilo,
    Mega,
    Giga,
    Tera,
    Peta,
    Tebi,
    Pebi,
}

pub fn selected_unit(cli: &Cli) -> Option<Unit> {
    if cli.bytes { Some(Unit::Bytes) }
    else if cli.kibi { Some(Unit::Kibi) }
    else if cli.mebi { Some(Unit::Mebi) }
    else if cli.gibi { Some(Unit::Gibi) }
    else if cli.kilo { Some(Unit::Kilo) }
    else if cli.mega { Some(Unit::Mega) }
    else if cli.giga { Some(Unit::Giga) }
    else if cli.tera { Some(Unit::Tera) }
    else if cli.peta { Some(Unit::Peta) }
    else if cli.tebi { Some(Unit::Tebi) }
    else if cli.pebi { Some(Unit::Pebi) }
    else { None }
}