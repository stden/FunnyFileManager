//! Google Search Console verifies a domain with a dedicated apex TXT record.
use crate::models::cloudflare_dns::{CloudflareDnsPanel, FormField, RecordForm, Target, View};
use crate::values::cloudflare_dns::{Change, CloudflareError, CreateKind, NewRecord, Proxy, Ttl};

const PREFIX: &str = "google-site-verification=";

pub fn google(panel: &mut CloudflareDnsPanel) {
    let Some(zone) = panel.selected_zone().cloned() else {
        "Select a zone first".clone_into(&mut panel.status);
        return;
    };
    let name = zone.name.clone();
    let mut form = RecordForm::new_record(
        zone,
        name,
        String::new(),
        "Paste the complete google-site-verification=... value for this zone.".to_owned(),
    );
    form.target = Target::Google;
    form.field = FormField::Content;
    form.proxy = Proxy::Unsupported;
    panel.view = View::Edit(Box::new(form));
}

pub(super) fn change(form: &RecordForm) -> Result<Change, CloudflareError> {
    let value = form.content.trim();
    let valid = value.strip_prefix(PREFIX).is_some_and(|token| {
        !token.is_empty()
            && value.len() <= 255
            && token
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
    });
    if !valid {
        return Err(CloudflareError::Invalid(
            "Expected google-site-verification=<token>".to_owned(),
        ));
    }
    Ok(Change::Create(NewRecord {
        zone: form.zone.clone(),
        name: form.zone.name.clone(),
        kind: CreateKind::Google,
        content: value.to_owned(),
        proxy: Proxy::Unsupported,
        ttl: Ttl::Automatic,
    }))
}

pub(super) fn unique(
    panel: &CloudflareDnsPanel,
    change: Change,
) -> Result<Change, CloudflareError> {
    if let Change::Create(new) = &change {
        if new.kind == CreateKind::Google
            && panel.records.iter().any(|r| {
                r.kind == "TXT"
                    && r.name.eq_ignore_ascii_case(&new.name)
                    && r.content.trim_matches('"') == new.content
            })
        {
            return Err(CloudflareError::Invalid(
                "This Google verification record already exists".to_owned(),
            ));
        }
    }
    Ok(change)
}
