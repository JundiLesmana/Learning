use axum::{routing::get, Router};
use tower_http::cors::CorsLayer;
use learning_notes::pages;

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(pages::home::handler))
        .route("/about", get(pages::about::handler))
        .route("/mylearn", get(pages::mylearn::handler))
        .route("/Insert-Sorting", get(pages::insert_sorting::handler))
        .route("/Bubble-Sorting", get(pages::bubble_sorting::handler))
        .route("/Selection-Sorting", get(pages::selection_sorting::handler))
        .route("/Quick-Sorting", get(pages::quick_sorting::handler))
        .route("/Merge-Sorting", get(pages::merge_sorting::handler))
        .route("/Shell-Sorting", get(pages::shell_sorting::handler))
        .route("/Sorting-Alasan", get(pages::sorting_reasons::handler))
        .route("/Benchmark", get(pages::compare::handler))
        .route("/Pointer", get(pages::pointer::handler))
        .route("/Distribusi-Normal", get(pages::statistics::handler))
        .route("/Pohon", get(pages::tree::handler))
        .route("/MST", get(pages::mst::handler))
        .route("/MST/", get(pages::mst::handler))
        .route("/Learning/MST/", get(pages::mst::handler))
        .route("/Learning/", get(pages::home::handler))
        .route("/Learning/about/", get(pages::about::handler))
        .route("/Learning/mylearn/", get(pages::mylearn::handler))
        .route("/Tree-Struktur-Data", get(pages::tree_learning::handler))
        .route("/Jaringan-Komputer", get(pages::network::handler))
        .route("/Nilai-Eigen", get(pages::eigen::handler))
        // .route("/Aljabar-Linear-Ilmu-Komputer", get(pages::linapps::handler))
        .layer(CorsLayer::permissive());

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("Server running at http://localhost:3000");
    axum::serve(listener, app).await.unwrap();
}
