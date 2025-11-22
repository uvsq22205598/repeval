use clap::Parser;

/// Analyse et évalue un ensemble de dépôts Git.
#[derive(Parser, Debug)]
pub struct Args {
    /// Répertoire racine contenant les dépôts
    pub root_dir: String,

    /// Fichier CSV d'entrée (noms, logins, etc.)
    pub input_csv: String,

    /// Fichier CSV de sortie
    pub output_csv: String,

    /// Fichier de configuration (commandes à exécuter)
    #[arg(short, long, default_value = "config.toml")]
    pub config_path: String,
}

pub fn parse_args() -> Args {
    Args::parse()
}
#[cfg(test)]
mod tests {
    use super::*; // importe le module parent (structure + fonction)

    #[test] 
    fn parse_args_from_example() {
        let args = Args::parse_from([
            "repeval", 
            "./repos", 
            "input.csv", 
            "output.csv",
            "-c",
            "config.toml",
        ]);

        assert_eq!(args.root_dir, "./repos");
        assert_eq!(args.input_csv, "input.csv");
        assert_eq!(args.output_csv, "output.csv");
        assert_eq!(args.config_path, "config.toml");
    }
}
