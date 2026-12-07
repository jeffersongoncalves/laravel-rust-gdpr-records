//! The privacy notice, rendered from the records of processing activities.

use std::fmt::Write as _;

use serde_json::Value;

use crate::{ProcessingActivity, config, export};

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#039;")
}

/// Language of the privacy notice.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Locale {
    #[default]
    En,
    De,
    Es,
    Fr,
}

struct Text {
    title: &'static str,
    updated_at: &'static str,
    controller: &'static str,
    controller_text: &'static str,
    address: &'static str,
    contact: &'static str,
    representative: &'static str,
    dpo: &'static str,
    processing: &'static str,
    purpose: &'static str,
    legal_basis: &'static str,
    data: &'static str,
    data_subjects: &'static str,
    recipients: &'static str,
    transfers: &'static str,
    retention: &'static str,
    none: &'static str,
    rights: &'static str,
    rights_intro: &'static str,
    rights_list: [&'static str; 7],
    withdraw: &'static str,
    rights_request: &'static str,
    rights_contact: &'static str,
    complaint: &'static str,
    /// Legal bases, categories, recipient roles and transfer mechanisms.
    labels: [(&'static str, &'static str); 16],
}

const EN: Text = Text {
    title: "Privacy notice",
    updated_at: "Last updated on :date.",
    controller: "Who is responsible for your data",
    controller_text: ":name is the controller of the personal data described in this notice.",
    address: "Address",
    contact: "Contact",
    representative: "Our representative in the EU",
    dpo: "Data protection officer",
    processing: "How we process your data",
    purpose: "Purpose",
    legal_basis: "Lawful basis",
    data: "Data",
    data_subjects: "Whose data",
    recipients: "Shared with",
    transfers: "Transfers outside the EEA",
    retention: "How long we keep it",
    none: "No processing activities registered yet.",
    rights: "Your rights",
    rights_intro: "Under the GDPR you have the right to:",
    rights_list: [
        "Access your personal data (Art. 15)",
        "Have inaccurate data rectified (Art. 16)",
        "Have your data erased (Art. 17)",
        "Restrict the processing (Art. 18)",
        "Receive your data in a portable format (Art. 20)",
        "Object to the processing, including for direct marketing (Art. 21)",
        "Not be subject to a decision based solely on automated processing (Art. 22)",
    ],
    withdraw: "Where we rely on your consent, you can withdraw it at any time. This does not affect processing carried out before you withdrew it.",
    rights_request: "Make a request",
    rights_contact: "To exercise your rights, contact us or our data protection officer.",
    complaint: "You also have the right to lodge a complaint with a supervisory authority",
    labels: [
        ("special", "special category"),
        ("criminal", "criminal records"),
        ("consent", "Your consent (Art. 6(1)(a))"),
        (
            "contract",
            "Performance of a contract with you (Art. 6(1)(b))",
        ),
        (
            "legal_obligation",
            "Compliance with a legal obligation (Art. 6(1)(c))",
        ),
        (
            "vital_interests",
            "Protection of vital interests (Art. 6(1)(d))",
        ),
        (
            "public_task",
            "A task in the public interest (Art. 6(1)(e))",
        ),
        (
            "legitimate_interests",
            "Our legitimate interests (Art. 6(1)(f))",
        ),
        ("processor", "processor"),
        ("controller", "controller"),
        ("public_authority", "public authority"),
        ("adequacy", "adequacy decision"),
        ("standard_clauses", "standard contractual clauses"),
        ("binding_corporate_rules", "binding corporate rules"),
        (
            "codes_certification",
            "approved code of conduct or certification",
        ),
        (
            "derogation",
            "derogation for a specific situation (Art. 49)",
        ),
    ],
};

const DE: Text = Text {
    title: "Datenschutzerklärung",
    updated_at: "Zuletzt aktualisiert am :date.",
    controller: "Wer für Ihre Daten verantwortlich ist",
    controller_text: ":name ist Verantwortlicher für die in dieser Erklärung beschriebenen personenbezogenen Daten.",
    address: "Anschrift",
    contact: "Kontakt",
    representative: "Unser Vertreter in der EU",
    dpo: "Datenschutzbeauftragter",
    processing: "Wie wir Ihre Daten verarbeiten",
    purpose: "Zweck",
    legal_basis: "Rechtsgrundlage",
    data: "Daten",
    data_subjects: "Betroffene Personen",
    recipients: "Empfänger",
    transfers: "Übermittlungen außerhalb des EWR",
    retention: "Speicherdauer",
    none: "Noch keine Verarbeitungstätigkeiten erfasst.",
    rights: "Ihre Rechte",
    rights_intro: "Nach der DSGVO haben Sie das Recht auf:",
    rights_list: [
        "Auskunft über Ihre personenbezogenen Daten (Art. 15)",
        "Berichtigung unrichtiger Daten (Art. 16)",
        "Löschung Ihrer Daten (Art. 17)",
        "Einschränkung der Verarbeitung (Art. 18)",
        "Datenübertragbarkeit (Art. 20)",
        "Widerspruch gegen die Verarbeitung, auch gegen Direktwerbung (Art. 21)",
        "Keiner ausschließlich automatisierten Entscheidung unterworfen zu werden (Art. 22)",
    ],
    withdraw: "Soweit wir uns auf Ihre Einwilligung stützen, können Sie diese jederzeit widerrufen. Die Rechtmäßigkeit der bis zum Widerruf erfolgten Verarbeitung bleibt davon unberührt.",
    rights_request: "Antrag stellen",
    rights_contact: "Um Ihre Rechte auszuüben, wenden Sie sich an uns oder an unseren Datenschutzbeauftragten.",
    complaint: "Sie haben außerdem das Recht, sich bei einer Aufsichtsbehörde zu beschweren",
    labels: [
        ("special", "besondere Kategorie"),
        ("criminal", "strafrechtliche Daten"),
        ("consent", "Ihre Einwilligung (Art. 6 Abs. 1 lit. a)"),
        (
            "contract",
            "Erfüllung eines Vertrags mit Ihnen (Art. 6 Abs. 1 lit. b)",
        ),
        (
            "legal_obligation",
            "Erfüllung einer rechtlichen Verpflichtung (Art. 6 Abs. 1 lit. c)",
        ),
        (
            "vital_interests",
            "Schutz lebenswichtiger Interessen (Art. 6 Abs. 1 lit. d)",
        ),
        (
            "public_task",
            "Aufgabe im öffentlichen Interesse (Art. 6 Abs. 1 lit. e)",
        ),
        (
            "legitimate_interests",
            "Unsere berechtigten Interessen (Art. 6 Abs. 1 lit. f)",
        ),
        ("processor", "Auftragsverarbeiter"),
        ("controller", "Verantwortlicher"),
        ("public_authority", "Behörde"),
        ("adequacy", "Angemessenheitsbeschluss"),
        ("standard_clauses", "Standardvertragsklauseln"),
        (
            "binding_corporate_rules",
            "verbindliche interne Datenschutzvorschriften",
        ),
        (
            "codes_certification",
            "genehmigte Verhaltensregeln oder Zertifizierung",
        ),
        ("derogation", "Ausnahme für bestimmte Fälle (Art. 49)"),
    ],
};

const ES: Text = Text {
    title: "Política de privacidad",
    updated_at: "Última actualización: :date.",
    controller: "Quién es responsable de sus datos",
    controller_text: ":name es el responsable del tratamiento de los datos personales descritos en esta política.",
    address: "Dirección",
    contact: "Contacto",
    representative: "Nuestro representante en la UE",
    dpo: "Delegado de protección de datos",
    processing: "Cómo tratamos sus datos",
    purpose: "Finalidad",
    legal_basis: "Base jurídica",
    data: "Datos",
    data_subjects: "Interesados",
    recipients: "Destinatarios",
    transfers: "Transferencias fuera del EEE",
    retention: "Plazo de conservación",
    none: "Aún no hay actividades de tratamiento registradas.",
    rights: "Sus derechos",
    rights_intro: "El RGPD le reconoce el derecho a:",
    rights_list: [
        "Acceder a sus datos personales (art. 15)",
        "Rectificar los datos inexactos (art. 16)",
        "Suprimir sus datos (art. 17)",
        "Limitar el tratamiento (art. 18)",
        "La portabilidad de sus datos (art. 20)",
        "Oponerse al tratamiento, también a la mercadotecnia directa (art. 21)",
        "No ser objeto de decisiones basadas únicamente en el tratamiento automatizado (art. 22)",
    ],
    withdraw: "Cuando nos basamos en su consentimiento, puede retirarlo en cualquier momento, sin que ello afecte a la licitud del tratamiento anterior.",
    rights_request: "Presentar una solicitud",
    rights_contact: "Para ejercer sus derechos, contáctenos o contacte a nuestro delegado de protección de datos.",
    complaint: "También tiene derecho a presentar una reclamación ante una autoridad de control",
    labels: [
        ("special", "categoría especial"),
        ("criminal", "datos penales"),
        ("consent", "Su consentimiento (art. 6(1)(a))"),
        (
            "contract",
            "La ejecución de un contrato con usted (art. 6(1)(b))",
        ),
        (
            "legal_obligation",
            "El cumplimiento de una obligación legal (art. 6(1)(c))",
        ),
        (
            "vital_interests",
            "La protección de intereses vitales (art. 6(1)(d))",
        ),
        (
            "public_task",
            "Una misión de interés público (art. 6(1)(e))",
        ),
        (
            "legitimate_interests",
            "Nuestros intereses legítimos (art. 6(1)(f))",
        ),
        ("processor", "encargado del tratamiento"),
        ("controller", "responsable del tratamiento"),
        ("public_authority", "autoridad pública"),
        ("adequacy", "decisión de adecuación"),
        ("standard_clauses", "cláusulas contractuales tipo"),
        ("binding_corporate_rules", "normas corporativas vinculantes"),
        (
            "codes_certification",
            "código de conducta o certificación aprobados",
        ),
        (
            "derogation",
            "excepción para situaciones específicas (art. 49)",
        ),
    ],
};

const FR: Text = Text {
    title: "Politique de confidentialité",
    updated_at: "Dernière mise à jour le :date.",
    controller: "Qui est responsable de vos données",
    controller_text: ":name est responsable du traitement des données personnelles décrites dans cette politique.",
    address: "Adresse",
    contact: "Contact",
    representative: "Notre représentant dans l'UE",
    dpo: "Délégué à la protection des données",
    processing: "Comment nous traitons vos données",
    purpose: "Finalité",
    legal_basis: "Base juridique",
    data: "Données",
    data_subjects: "Personnes concernées",
    recipients: "Destinataires",
    transfers: "Transferts hors de l'EEE",
    retention: "Durée de conservation",
    none: "Aucune activité de traitement enregistrée pour le moment.",
    rights: "Vos droits",
    rights_intro: "Le RGPD vous donne le droit :",
    rights_list: [
        "d'accéder à vos données personnelles (art. 15)",
        "de faire rectifier des données inexactes (art. 16)",
        "de faire effacer vos données (art. 17)",
        "de limiter le traitement (art. 18)",
        "à la portabilité de vos données (art. 20)",
        "de vous opposer au traitement, y compris à la prospection (art. 21)",
        "de ne pas faire l'objet d'une décision fondée exclusivement sur un traitement automatisé (art. 22)",
    ],
    withdraw: "Lorsque nous nous fondons sur votre consentement, vous pouvez le retirer à tout moment, sans remettre en cause le traitement effectué avant ce retrait.",
    rights_request: "Faire une demande",
    rights_contact: "Pour exercer vos droits, contactez-nous ou contactez notre délégué à la protection des données.",
    complaint: "Vous avez également le droit d'introduire une réclamation auprès d'une autorité de contrôle",
    labels: [
        ("special", "catégorie particulière"),
        ("criminal", "données pénales"),
        ("consent", "Votre consentement (art. 6(1)(a))"),
        (
            "contract",
            "L'exécution d'un contrat avec vous (art. 6(1)(b))",
        ),
        (
            "legal_obligation",
            "Le respect d'une obligation légale (art. 6(1)(c))",
        ),
        (
            "vital_interests",
            "La sauvegarde des intérêts vitaux (art. 6(1)(d))",
        ),
        ("public_task", "Une mission d'intérêt public (art. 6(1)(e))"),
        (
            "legitimate_interests",
            "Nos intérêts légitimes (art. 6(1)(f))",
        ),
        ("processor", "sous-traitant"),
        ("controller", "responsable du traitement"),
        ("public_authority", "autorité publique"),
        ("adequacy", "décision d'adéquation"),
        ("standard_clauses", "clauses contractuelles types"),
        (
            "binding_corporate_rules",
            "règles d'entreprise contraignantes",
        ),
        (
            "codes_certification",
            "code de conduite ou certification approuvés",
        ),
        (
            "derogation",
            "dérogation pour une situation particulière (art. 49)",
        ),
    ],
};

impl Text {
    fn label<'a>(&self, key: &'a str) -> &'a str {
        self.labels
            .iter()
            .find(|(k, _)| *k == key)
            .map_or(key, |(_, label)| label)
    }
}

fn str_of(value: &Value) -> Option<&str> {
    value.as_str().filter(|text| !text.is_empty())
}

fn items(value: &Value) -> &[Value] {
    value.as_array().map_or(&[], Vec::as_slice)
}

/// `"name (label)"` for each item of a list of objects.
fn named(t: &Text, list: &Value, name: &str, extra: &str) -> String {
    items(list)
        .iter()
        .map(|item| {
            let base = item[name].as_str().unwrap_or_default().to_owned();
            match str_of(&item[extra]) {
                Some(key) => format!("{base} ({})", t.label(key)),
                None => base,
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

fn dpo(out: &mut String, t: &Text, dpo: &Value) {
    let (name, email, phone) = (
        str_of(&dpo["name"]),
        str_of(&dpo["email"]),
        str_of(&dpo["phone"]),
    );
    if name.is_none() && email.is_none() {
        return;
    }
    let _ = write!(out, "<address class=\"gdpr-dpo\">{}:", escape(t.dpo));
    if let Some(name) = name {
        let _ = write!(out, " <span>{}</span>", escape(name));
    }
    if let Some(email) = email {
        let email = escape(email);
        let _ = write!(out, " &middot; <a href=\"mailto:{email}\">{email}</a>");
    }
    if let Some(phone) = phone {
        let digits: String = phone
            .chars()
            .filter(|c| c.is_ascii_digit() || *c == '+')
            .collect();
        let _ = write!(
            out,
            " &middot; <a href=\"tel:{digits}\">{}</a>",
            escape(phone)
        );
    }
    out.push_str("</address>");
}

fn entry(out: &mut String, term: &str, value: &str) {
    let _ = write!(out, "<dt>{}</dt><dd>{}</dd>", escape(term), escape(value));
}

/// The privacy notice (Arts. 13 and 14) as an HTML `<article class="gdpr-privacy-policy">`, built
/// from the records: controller, representative and DPO, each activity, the data subject rights
/// (Arts. 15 to 22), consent withdrawal when an activity relies on consent, and the supervisory
/// authority. `rights_url` links to where requests are made; without it, the DPO is the contact.
///
/// # Errors
///
/// When the query fails.
pub async fn privacy_notice(locale: Locale, rights_url: Option<&str>) -> laravel::Result<String> {
    let t = match locale {
        Locale::En => &EN,
        Locale::De => &DE,
        Locale::Es => &ES,
        Locale::Fr => &FR,
    };
    let ropa = export().await?;
    let updated_at = ProcessingActivity::query()
        .get()
        .await?
        .into_iter()
        .map(|activity| activity.updated_at)
        .max();

    let mut out = String::from("<article class=\"gdpr-privacy-policy\">");
    let _ = write!(out, "<h2>{}</h2>", escape(t.title));
    if let Some(at) = updated_at {
        let date = at.strftime("%d/%m/%Y").to_string();
        let _ = write!(
            out,
            "<p>{}</p>",
            escape(&t.updated_at.replace(":date", &date))
        );
    }

    let _ = write!(out, "<section><h3>{}</h3>", escape(t.controller));
    let controller = &ropa["controller"];
    if let Some(name) = str_of(&controller["name"]) {
        let _ = write!(
            out,
            "<p>{}</p>",
            escape(&t.controller_text.replace(":name", name))
        );
    }
    out.push_str("<ul>");
    for (label, key) in [(t.address, "address"), (t.contact, "contact")] {
        if let Some(value) = str_of(&controller[key]) {
            let _ = write!(out, "<li>{}: {}</li>", escape(label), escape(value));
        }
    }
    let representative = &ropa["representative"];
    if let Some(name) = str_of(&representative["name"]) {
        let _ = write!(out, "<li>{}: {}", escape(t.representative), escape(name));
        if let Some(contact) = str_of(&representative["contact"]) {
            let _ = write!(out, " &middot; {}", escape(contact));
        }
        out.push_str("</li>");
    }
    out.push_str("</ul>");
    dpo(&mut out, t, &ropa["dpo"]);
    out.push_str("</section>");

    let _ = write!(out, "<section><h3>{}</h3>", escape(t.processing));
    let activities = items(&ropa["activities"]);
    if activities.is_empty() {
        let _ = write!(out, "<p>{}</p>", escape(t.none));
    }
    for activity in activities {
        let _ = write!(
            out,
            "<section><h4>{}</h4><dl>",
            escape(activity["name"].as_str().unwrap_or_default())
        );
        entry(
            &mut out,
            t.purpose,
            activity["purpose"].as_str().unwrap_or_default(),
        );
        if let Some(basis) = str_of(&activity["legal_basis"]) {
            entry(&mut out, t.legal_basis, t.label(basis));
        }
        let mut data: Vec<String> = items(&activity["data_categories"])
            .iter()
            .filter_map(|c| c.as_str().map(str::to_owned))
            .collect();
        for row in items(&activity["personal_data"]) {
            let mut column = row["column"].as_str().unwrap_or_default().replace('_', " ");
            if let Some(category @ ("special" | "criminal")) = row["category"].as_str() {
                column = format!("{column} ({})", t.label(category));
            }
            if !data.contains(&column) {
                data.push(column);
            }
        }
        if !data.is_empty() {
            entry(&mut out, t.data, &data.join(", "));
        }
        let subjects: Vec<&str> = items(&activity["data_subjects"])
            .iter()
            .filter_map(Value::as_str)
            .collect();
        if !subjects.is_empty() {
            entry(&mut out, t.data_subjects, &subjects.join(", "));
        }
        if !items(&activity["recipients"]).is_empty() {
            entry(
                &mut out,
                t.recipients,
                &named(t, &activity["recipients"], "name", "role"),
            );
        }
        if !items(&activity["international_transfers"]).is_empty() {
            entry(
                &mut out,
                t.transfers,
                &named(
                    t,
                    &activity["international_transfers"],
                    "country",
                    "mechanism",
                ),
            );
        }
        if let Some(retention) = str_of(&activity["retention"]) {
            entry(&mut out, t.retention, retention);
        }
        out.push_str("</dl></section>");
    }
    out.push_str("</section>");

    let _ = write!(
        out,
        "<section><h3>{}</h3><p>{}</p><ul>",
        escape(t.rights),
        escape(t.rights_intro)
    );
    for right in t.rights_list {
        let _ = write!(out, "<li>{}</li>", escape(right));
    }
    out.push_str("</ul>");
    if activities
        .iter()
        .any(|activity| activity["legal_basis"] == "consent")
    {
        let _ = write!(out, "<p>{}</p>", escape(t.withdraw));
    }
    match rights_url {
        Some(url) => {
            let _ = write!(
                out,
                "<p><a href=\"{}\">{}</a></p>",
                escape(url),
                escape(t.rights_request)
            );
        }
        None => {
            let _ = write!(out, "<p>{}</p>", escape(t.rights_contact));
        }
    }
    let authority = config().supervisory_authority;
    let _ = write!(out, "<p>{}", escape(t.complaint));
    match (authority.name.as_deref(), authority.url.as_deref()) {
        (Some(name), Some(url)) => {
            let _ = write!(out, ": <a href=\"{}\">{}</a>.", escape(url), escape(name));
        }
        (Some(name), None) => {
            let _ = write!(out, ": {}.", escape(name));
        }
        _ => out.push('.'),
    }
    out.push_str("</p></section></article>");
    Ok(out)
}
