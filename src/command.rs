//! The `ziggy:generate` command.

use std::path::{Path, PathBuf};

use laravel::Application;
use laravel::console::{Console, clap};

use crate::config::ZiggyConfig;
use crate::{Error, discover, generate};

/// Generate a JavaScript file containing Ziggy's routes and configuration.
#[derive(clap::Parser)]
#[command(name = "ziggy:generate")]
pub struct Generate {
    /// Path to the generated JavaScript file [default: resources/js/ziggy.js].
    path: Option<String>,
    /// Also generate TypeScript declarations next to the JavaScript file.
    #[arg(long)]
    types: bool,
    /// Generate only the TypeScript declarations.
    #[arg(long)]
    types_only: bool,
    /// The application URL, instead of `APP_URL`.
    #[arg(long, value_name = "URL")]
    url: Option<String>,
    /// Only include the routes of this configured group.
    #[arg(long, value_name = "NAME")]
    group: Option<String>,
    /// Print the config as JSON instead of writing files.
    #[arg(long)]
    json: bool,
}

#[laravel::console::command]
impl Generate {
    async fn handle(self, app: &Application, console: &mut Console) -> laravel::Result<u8> {
        let config = app
            .config()
            .get::<ZiggyConfig>()
            .cloned()
            .unwrap_or_default();
        let url = self
            .url
            .clone()
            .unwrap_or_else(|| app.config().app.url.clone());
        let routes = discover::routes(app.routes());

        let generated = match generate(&routes, &config, &url, self.group.as_deref()) {
            Ok(generated) => generated,
            Err(Error::Collisions(collisions)) => {
                for collision in collisions {
                    console.error(collision.to_string());
                }
                return Ok(1);
            }
            Err(error) => {
                console.error(error.to_string());
                return Ok(1);
            }
        };

        for skipped in &generated.skipped {
            console.warn(format!("Skipped {skipped}"));
        }

        if self.json {
            console.line(generated.ziggy.to_json());
            return Ok(0);
        }

        let base = &app.config().app.base_path;
        let path = self.path.as_deref().unwrap_or(&config.output_path);
        let (js, types) = output_paths(base, path);

        if !self.types_only {
            write(&js, &generated.ziggy.to_js())?;
            console.success(format!("Wrote {}", js.display()));
        }
        if self.types || self.types_only || config.types {
            write(&types, &generated.ziggy.to_types())?;
            console.success(format!("Wrote {}", types.display()));
        }

        Ok(0)
    }
}

/// The JavaScript and declaration paths for an output path, as PHP Ziggy chooses them: a
/// directory gets `ziggy.js` and `ziggy.d.ts`, and a file's extension is replaced.
fn output_paths(base: &Path, path: &str) -> (PathBuf, PathBuf) {
    let mut path = base.join(path);
    if path.is_dir() {
        path.push("ziggy");
    }

    let path = path.to_string_lossy();
    let stem = [".d.ts", ".ts", ".js"]
        .iter()
        .find_map(|extension| path.strip_suffix(extension))
        .unwrap_or(&path);

    (
        PathBuf::from(format!("{stem}.js")),
        PathBuf::from(format!("{stem}.d.ts")),
    )
}

fn write(path: &Path, contents: &str) -> laravel::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, contents)?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn output_paths_replace_the_extension() {
        let base = Path::new("/app");

        assert_eq!(
            output_paths(base, "resources/js/ziggy.js"),
            (
                "/app/resources/js/ziggy.js".into(),
                "/app/resources/js/ziggy.d.ts".into()
            )
        );
        assert_eq!(
            output_paths(base, "resources/js/routes.d.ts"),
            (
                "/app/resources/js/routes.js".into(),
                "/app/resources/js/routes.d.ts".into()
            )
        );
        assert_eq!(
            output_paths(base, "/elsewhere/ziggy"),
            ("/elsewhere/ziggy.js".into(), "/elsewhere/ziggy.d.ts".into())
        );
    }
}
