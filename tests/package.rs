use laravel::http::Json;
use laravel::prelude::Valid;
use laravel::testing::prelude::*;
use sashimi::{Model, SashimiServiceProvider};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Debug, Serialize, Deserialize)]
struct Country {
    code: String,
    name: String,
    dial: String,
    eu: bool,
}

impl Model for Country {
    type Key = String;

    fn key(&self) -> String {
        self.code.clone()
    }

    fn rows() -> Vec<Self> {
        sashimi::csv(include_str!("data/countries.csv"))
    }
}

#[derive(Debug, Serialize)]
struct Plan {
    id: i64,
    name: &'static str,
}

impl Model for Plan {
    type Key = i64;

    fn key(&self) -> i64 {
        self.id
    }

    fn rows() -> Vec<Self> {
        vec![
            Plan {
                id: 1,
                name: "Solo",
            },
            Plan {
                id: 2,
                name: "Team",
            },
        ]
    }
}

#[laravel::input]
#[validate(anyone)]
pub struct StoreAddress {
    #[validate(required, sashimi::exists::<Country>())]
    country: String,
    #[validate(sashimi::exists::<Plan>())]
    plan: Option<i64>,
}

async fn store(Valid(address): Valid<StoreAddress>) -> Json<Value> {
    let country = Country::find(address.country.as_str()).map(|country| country.name.as_str());

    Json(json!({ "country": country, "plan": address.plan }))
}

async fn show(
    laravel::prelude::Params(code): laravel::prelude::Params<String>,
) -> laravel::Result<Json<&'static Country>> {
    Ok(Json(Country::find_or_fail(code.as_str())?))
}

fn create() -> Application {
    sashimi::show::<Country>("countries");
    sashimi::show::<Plan>("plans");

    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(SashimiServiceProvider);
        })
        .with_routing(|routing, _| {
            routing.api(|route| {
                route.post("/addresses", store);
                route.get("/countries/{code}", show);
            });
        })
        .create()
}

#[test]
fn rows_from_a_file_are_typed_and_found() {
    assert_eq!(Country::count(), 3);
    assert_eq!(
        Country::find("CH").map(|country| country.dial.as_str()),
        Some("0041")
    );
    assert_eq!(Country::filter(|country| country.eu).len(), 2);
    assert!(Country::find("XX").is_none());
}

#[laravel::test(app = create)]
async fn a_submitted_value_must_be_a_key(app: Application) {
    let accepted = app
        .post("/api/addresses")
        .json(json!({ "country": "DE", "plan": 2 }))
        .await;
    accepted.assert_ok();
    assert_eq!(accepted.json(), json!({ "country": "Germany", "plan": 2 }));

    app.post("/api/addresses")
        .json(json!({ "country": "CH" }))
        .await
        .assert_ok();

    let refused = app
        .post("/api/addresses")
        .json(json!({ "country": "XX", "plan": 9 }))
        .await;
    refused.assert_status(422);
    assert_eq!(
        refused.json()["errors"]["country"][0],
        "The selected country is invalid."
    );
    assert_eq!(
        refused.json()["errors"]["plan"][0],
        "The selected plan is invalid."
    );

    app.post("/api/addresses")
        .json(json!({ "country": ["CH"] }))
        .await
        .assert_status(422);
}

#[laravel::test(app = create)]
async fn a_key_from_an_address_is_found_or_a_404(app: Application) {
    let found = app.get("/api/countries/FR").await;
    found.assert_ok();
    assert_eq!(found.json()["name"], "France");

    app.get("/api/countries/XX").await.assert_not_found();
}

#[laravel::test(app = create)]
async fn shown_models_are_listed_and_read_by_agents(app: Application) {
    let listed = app.command("sashimi:list").await;
    listed.assert_successful();
    listed.assert_output_contains("countries");
    listed.assert_output_contains("Country");
    listed.assert_output_contains("dial");

    let models = mcp::testing::tool("sashimi_models", json!({})).await;
    let told = models.assert_ok().structured();
    assert_eq!(
        (&told["models"][0]["name"], &told["models"][0]["model"]),
        (&json!("countries"), &json!("Country"))
    );
    assert_eq!(told["models"][0]["rows"], 3);
    let mut fields: Vec<&str> = told["models"][0]["fields"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_str)
        .collect();
    fields.sort_unstable();
    assert_eq!(fields, ["code", "dial", "eu", "name"]);
    assert_eq!(told["models"][1]["name"], "plans");

    let one =
        mcp::testing::tool("sashimi_rows", json!({ "model": "countries", "key": "CH" })).await;
    assert_eq!(
        one.assert_ok().structured()["rows"][0]["name"],
        "Switzerland"
    );

    let searched = mcp::testing::tool(
        "sashimi_rows",
        json!({ "model": "countries", "search": "germ" }),
    )
    .await;
    assert_eq!(searched.assert_ok().structured()["matching"], 1);

    let all = mcp::testing::tool("sashimi_rows", json!({ "model": "plans" })).await;
    assert_eq!(
        all.assert_ok().structured()["rows"]
            .as_array()
            .unwrap()
            .len(),
        2
    );

    mcp::testing::tool("sashimi_rows", json!({ "model": "secrets" }))
        .await
        .assert_has_errors()
        .assert_see("countries, plans");
}
