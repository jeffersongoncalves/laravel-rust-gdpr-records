//! GDPR records of processing activities (Art. 30) for Laravel for Rust: the controller, its EU
//! representative (Art. 27), the DPO (Art. 37(7)) and each processing activity, joined with the
//! personal data declared on the `laravel-rust-gdpr` models it processes. `gdpr:ropa` prints or
//! exports them, and [`privacy_notice`] renders a privacy notice (Arts. 13 and 14) from them in
//! English, German, Spanish or French.

mod policy;

use laravel::config::{Config, Env};
use laravel::console::clap;
use laravel::container::Registrar;
use laravel::db::Json;
use laravel::foundation::ServiceProvider;
use laravel::model::{create, model};
use laravel::time::Timestamp;
use laravel_rust_gdpr::LegalBasis;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub use policy::{Locale, privacy_notice};

#[model(table = "gdpr_processing_activities")]
pub struct ProcessingActivity {
    pub id: i64,
    pub name: String,
    pub purpose: String,
    pub legal_basis: Option<String>,
    pub data_subjects: Option<Json<Vec<String>>>,
    pub data_categories: Option<Json<Vec<String>>>,
    pub models: Option<Json<Vec<String>>>,
    pub recipients: Option<Json<Vec<Recipient>>>,
    pub international_transfers: Option<Json<Vec<Transfer>>>,
    pub retention: Option<String>,
    pub security_measures: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// Who the data is shared with. `role`: `processor`, `controller` or `public_authority`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Recipient {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
}

/// A transfer outside the EEA (Chapter V). `mechanism`: `adequacy`, `standard_clauses`,
/// `binding_corporate_rules`, `codes_certification` or `derogation` (Art. 49).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Transfer {
    pub country: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mechanism: Option<String>,
}

/// A processing activity to register.
#[derive(Debug, Clone, Default)]
pub struct Activity {
    pub name: String,
    pub purpose: String,
    pub legal_basis: Option<LegalBasis>,
    pub data_subjects: Vec<String>,
    pub data_categories: Vec<String>,
    /// Privacy model names (`ModelSpec::new("Customer", ..)`): their declared columns join the record.
    pub models: Vec<String>,
    pub recipients: Vec<Recipient>,
    pub international_transfers: Vec<Transfer>,
    pub retention: Option<String>,
    pub security_measures: Option<String>,
}

/// Controller, representative, DPO and supervisory authority, from env.
#[derive(Debug, Clone, Default, Serialize)]
pub struct RecordsConfig {
    /// `GDPR_CONTROLLER_NAME` (default `APP_NAME`), `GDPR_CONTROLLER_ADDRESS`, `GDPR_CONTROLLER_CONTACT`.
    pub controller: Controller,
    /// `GDPR_REPRESENTATIVE_NAME`, `GDPR_REPRESENTATIVE_CONTACT`: for controllers outside the EU.
    pub representative: Representative,
    /// `GDPR_DPO_NAME`, `GDPR_DPO_EMAIL`, `GDPR_DPO_PHONE`.
    pub dpo: Dpo,
    /// `GDPR_SUPERVISORY_AUTHORITY`, `GDPR_SUPERVISORY_AUTHORITY_URL`: where to complain (Art. 13(2)(d)).
    pub supervisory_authority: SupervisoryAuthority,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct Controller {
    pub name: Option<String>,
    pub address: Option<String>,
    pub contact: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct Representative {
    pub name: Option<String>,
    pub contact: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct SupervisoryAuthority {
    pub name: Option<String>,
    pub url: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct Dpo {
    pub name: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
}

pub(crate) fn config() -> RecordsConfig {
    laravel::config::config().section::<RecordsConfig>().clone()
}

fn list<T: Clone>(value: Option<&Json<Vec<T>>>) -> Vec<T> {
    value.map(|json| json.0.clone()).unwrap_or_default()
}

/// Register a processing activity.
///
/// # Errors
///
/// When the insert fails.
pub async fn register(activity: Activity) -> laravel::Result<ProcessingActivity> {
    create!(ProcessingActivity {
        name: activity.name,
        purpose: activity.purpose,
        legal_basis: activity.legal_basis.map(|basis| basis.as_str().to_owned()),
        data_subjects: Some(Json(activity.data_subjects)),
        data_categories: Some(Json(activity.data_categories)),
        models: Some(Json(activity.models)),
        recipients: Some(Json(activity.recipients)),
        international_transfers: Some(Json(activity.international_transfers)),
        retention: activity.retention,
        security_measures: activity.security_measures,
    })
    .await
}

/// The DPO (Art. 37(7)).
#[must_use]
pub fn dpo() -> Dpo {
    config().dpo
}

/// The records of processing activities (Art. 30(1)): controller, representative, DPO, and each
/// activity (by name) with the
/// declared personal data (`table`, `column`, `category`, `retention`) of the models it processes.
///
/// # Errors
///
/// When the query fails.
pub async fn export() -> laravel::Result<Value> {
    let inventory = laravel_rust_gdpr::privacy::inventory();
    let config = config();
    let activities = ProcessingActivity::query()
        .order_by(ProcessingActivity::name.asc())
        .get()
        .await?;
    let activities: Vec<Value> = activities
        .iter()
        .map(|activity| {
            let models = list(activity.models.as_ref());
            let personal_data: Vec<Value> = models
                .iter()
                .flat_map(|model| {
                    inventory
                        .iter()
                        .filter(move |row| row.get("model") == Some(model))
                })
                .map(|row| {
                    json!({
                        "table": row.get("table"),
                        "column": row.get("column"),
                        "category": row.get("category"),
                        "retention": row.get("retention").filter(|r| !r.is_empty()),
                    })
                })
                .collect();
            json!({
                "name": activity.name,
                "purpose": activity.purpose,
                "legal_basis": activity.legal_basis,
                "data_subjects": list(activity.data_subjects.as_ref()),
                "data_categories": list(activity.data_categories.as_ref()),
                "personal_data": personal_data,
                "recipients": list(activity.recipients.as_ref()),
                "international_transfers": list(activity.international_transfers.as_ref()),
                "retention": activity.retention,
                "security_measures": activity.security_measures,
            })
        })
        .collect();
    Ok(json!({
        "controller": config.controller,
        "representative": config.representative,
        "dpo": config.dpo,
        "activities": activities,
    }))
}

fn joined<'a>(values: impl Iterator<Item = &'a str>) -> String {
    let text = values.collect::<Vec<_>>().join(", ");
    if text.is_empty() { "-".into() } else { text }
}

/// `gdpr:ropa [--json]`: the records of processing activities.
#[derive(clap::Parser)]
#[command(
    name = "gdpr:ropa",
    about = "Print the GDPR records of processing activities (Art. 30)"
)]
pub struct RopaCommand {
    /// Print the full record as JSON.
    #[arg(long)]
    json: bool,
}

#[laravel::console::command]
impl RopaCommand {
    async fn handle(self) -> laravel::Result<()> {
        let ropa = export().await?;
        if self.json {
            println!("{ropa:#}");
            return Ok(());
        }
        println!("Activity | Legal basis | Personal data | Recipients | International | Retention");
        for activity in ropa["activities"].as_array().into_iter().flatten() {
            let text = |key: &str| activity[key].as_str().unwrap_or("-").to_owned();
            let rows = activity["personal_data"]
                .as_array()
                .cloned()
                .unwrap_or_default();
            let columns: Vec<String> = rows
                .iter()
                .map(|row| {
                    format!(
                        "{}.{}",
                        row["table"].as_str().unwrap_or_default(),
                        row["column"].as_str().unwrap_or_default()
                    )
                })
                .collect();
            let names = |key: &str, field: &str| -> String {
                let items = activity[key].as_array().cloned().unwrap_or_default();
                joined(items.iter().filter_map(|item| item[field].as_str()))
            };
            println!(
                "{} | {} | {} | {} | {} | {}",
                text("name"),
                text("legal_basis"),
                joined(columns.iter().map(String::as_str)),
                names("recipients", "name"),
                names("international_transfers", "country"),
                text("retention"),
            );
        }
        if ropa["dpo"]["email"].is_null() {
            println!("No data protection officer contact: set GDPR_DPO_EMAIL (Art. 37(7)).");
        }
        Ok(())
    }
}

/// Registers the `gdpr_processing_activities` migration and `gdpr:ropa`.
pub struct GdprRecordsServiceProvider;

impl ServiceProvider for GdprRecordsServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        let get = |name: &str| env.get::<String>(name).filter(|value| !value.is_empty());
        config.set(RecordsConfig {
            controller: Controller {
                name: get("GDPR_CONTROLLER_NAME").or_else(|| get("APP_NAME")),
                address: get("GDPR_CONTROLLER_ADDRESS"),
                contact: get("GDPR_CONTROLLER_CONTACT"),
            },
            representative: Representative {
                name: get("GDPR_REPRESENTATIVE_NAME"),
                contact: get("GDPR_REPRESENTATIVE_CONTACT"),
            },
            dpo: Dpo {
                name: get("GDPR_DPO_NAME"),
                email: get("GDPR_DPO_EMAIL"),
                phone: get("GDPR_DPO_PHONE"),
            },
            supervisory_authority: SupervisoryAuthority {
                name: get("GDPR_SUPERVISORY_AUTHORITY"),
                url: get("GDPR_SUPERVISORY_AUTHORITY_URL"),
            },
        });
    }

    fn register(&self, app: &mut Registrar) {
        app.migrations().add(migrations());
        app.commands().add::<RopaCommand>();
    }
}

laravel::db::migrations!(fn migrations = "database/migrations");
