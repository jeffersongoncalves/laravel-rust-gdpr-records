use laravel::config::Env;
use laravel::testing::prelude::*;
use laravel_rust_gdpr::{
    DataCategory, Field, GdprField, GdprServiceProvider, LegalBasis, ModelSpec,
};
use laravel_rust_gdpr_records::{
    Activity, GdprRecordsServiceProvider, Locale, Recipient, Transfer, export, privacy_notice,
    register,
};

fn app() -> Application {
    Application::configure()
        .replace_env(Env::from_iter([
            ("APP_ENV", "testing"),
            (
                "APP_KEY",
                "base64:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=",
            ),
            ("APP_NAME", "Acme"),
            ("GDPR_CONTROLLER_ADDRESS", "1 Main St, Dublin"),
            ("GDPR_REPRESENTATIVE_NAME", "EU Rep Ltd"),
            ("GDPR_DPO_NAME", "Bia"),
            ("GDPR_DPO_EMAIL", "dpo@acme.test"),
            ("GDPR_SUPERVISORY_AUTHORITY", "Data Protection Commission"),
            (
                "GDPR_SUPERVISORY_AUTHORITY_URL",
                "https://www.dataprotection.ie",
            ),
            ("DB_CONNECTION", "primary"),
            ("DATABASE_URL", "sqlite::memory:"),
        ]))
        .with_providers(|providers| {
            providers.add(
                GdprServiceProvider::new().model(
                    ModelSpec::new("Customer", "customers")
                        .field(Field::new("email"))
                        .field(Field::new("health_notes").category(DataCategory::Special)),
                ),
            );
            providers.add(GdprRecordsServiceProvider);
        })
        .refresh_database()
        .create()
}

#[tokio::test]
async fn exports_the_records_and_renders_the_notice() {
    app()
        .scope(async || {
            let empty = privacy_notice(Locale::En, None).await?;
            assert!(empty.contains("No processing activities registered yet."));
            assert!(!empty.contains("withdraw"), "no consent-based activity");

            register(Activity {
                name: "Newsletter".into(),
                purpose: "Send <news>".into(),
                legal_basis: Some(LegalBasis::Consent),
                data_subjects: vec!["Subscribers".into()],
                models: vec!["Customer".into()],
                recipients: vec![Recipient {
                    name: "Mailchimp".into(),
                    role: Some("processor".into()),
                }],
                international_transfers: vec![Transfer {
                    country: "United States".into(),
                    mechanism: Some("standard_clauses".into()),
                }],
                retention: Some("Until you unsubscribe".into()),
                ..Activity::default()
            })
            .await?;

            let ropa = export().await?;
            assert_eq!(ropa["controller"]["name"], "Acme");
            assert_eq!(ropa["controller"]["address"], "1 Main St, Dublin");
            assert_eq!(ropa["representative"]["name"], "EU Rep Ltd");
            assert_eq!(ropa["dpo"]["email"], "dpo@acme.test");
            let activity = &ropa["activities"][0];
            assert_eq!(activity["legal_basis"], "consent");
            assert_eq!(activity["personal_data"][1]["category"], "special");

            let en = privacy_notice(Locale::En, Some("/privacy/requests")).await?;
            assert!(en.contains("Acme is the controller"));
            assert!(en.contains("Address: 1 Main St, Dublin"));
            assert!(en.contains("Our representative in the EU: EU Rep Ltd"));
            assert!(en.contains("Send &lt;news&gt;"), "escaped");
            assert!(en.contains("Your consent (Art. 6(1)(a))"));
            assert!(en.contains("email, health notes (special category)"));
            assert!(en.contains("Mailchimp (processor)"));
            assert!(en.contains("United States (standard contractual clauses)"));
            assert!(en.contains("you can withdraw it at any time"));
            assert!(en.contains("href=\"mailto:dpo@acme.test\""));
            assert!(en.contains("href=\"/privacy/requests\""));
            assert!(en.contains(
                "<a href=\"https://www.dataprotection.ie\">Data Protection Commission</a>."
            ));

            let de = privacy_notice(Locale::De, None).await?;
            assert!(de.contains("Ihre Einwilligung (Art. 6 Abs. 1 lit. a)"));
            assert!(de.contains("Mailchimp (Auftragsverarbeiter)"));
            let fr = privacy_notice(Locale::Fr, None).await?;
            assert!(fr.contains("Mailchimp (sous-traitant)"));
            assert!(fr.contains("l&#039;EEE"), "escaped apostrophe");
            let es = privacy_notice(Locale::Es, None).await?;
            assert!(es.contains("Mailchimp (encargado del tratamiento)"));
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}
