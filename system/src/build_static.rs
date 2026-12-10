use learning_notes::pages::{home, about, mylearn, insert_sorting, bubble_sorting, selection_sorting, quick_sorting, merge_sorting, shell_sorting, compare, pointer, statistics, tree, mst, tree_learning, network, eigen};
use std::fs;
use std::path::Path;

async fn routes() -> Vec<(&'static str, String)> {
    vec![
        ("index.html", home::handler().await.0),
        ("about/index.html", about::handler().await.0),
        ("mylearn/index.html", mylearn::handler().await.0),
        ("Insert-Sorting/index.html", insert_sorting::handler().await.0),
        ("Bubble-Sorting/index.html", bubble_sorting::handler().await.0),
        ("Selection-Sorting/index.html", selection_sorting::handler().await.0),
        ("Quick-Sorting/index.html", quick_sorting::handler().await.0),
        ("Merge-Sorting/index.html", merge_sorting::handler().await.0),
        ("Shell-Sorting/index.html", shell_sorting::handler().await.0),
        ("Benchmark/index.html", compare::handler().await.0),
        ("Pointer/index.html", pointer::handler().await.0),
        ("Distribusi-Normal/index.html", statistics::handler().await.0),
        ("Pohon/index.html", tree::handler().await.0),
        ("MST/index.html", mst::handler().await.0),
        ("Tree-Struktur-Data/index.html", tree_learning::handler().await.0),
        ("Jaringan-Komputer/index.html", network::handler().await.0),
        ("Nilai-Eigen/index.html", eigen::handler().await.0),
    ]
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let out_dir = Path::new("docs");
    fs::create_dir_all(out_dir)?;

    for (path, html) in routes().await {
        let full_path = out_dir.join(path);
        if let Some(parent) = full_path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&full_path, html)?;
        println!("Generated: {}", full_path.display());
    }

    // 404 fallback untuk SPA routing di GitHub Pages subpath
    let not_found = home::handler().await.0;
    fs::write(out_dir.join("404.html"), not_found)?;
    println!("Generated: 404.html");

    let nojekyll = out_dir.join(".nojekyll");
    fs::write(nojekyll, "")?;
    println!("Generated: .nojekyll");

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn mst_navigation_has_a_generated_destination() {
        let routes = routes().await;
        let mylearn = routes.iter().find(|(path, _)| *path == "mylearn/index.html").unwrap();
        let mst = routes.iter().find(|(path, _)| *path == "MST/index.html").unwrap();
        assert!(mylearn.1.contains("href=\"/Learning/MST/\""));
        assert!(mst.1.contains("<h1>Studi Kasus: Minimum Spanning Tree</h1>"));
        assert!(mst.1.contains("function kruskal("));
    }
}