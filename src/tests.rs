use chrono::NaiveDate;

use crate::{
    Address, AddressKind, Email, EmailKind, Error, Link, LinkKind, Organization, Phone, PhoneKind,
    Photo, VCARD_MIME, VCard, Version,
};

fn card() -> VCard {
    let mut card = VCard::default();
    card.set_name(Some("Doe"), Some("Ada"), Some("M"), Some("Dr"), Some("PhD"))
        .unwrap();
    card
}

#[test]
fn renders_a_full_vcard_3() {
    let mut card = card();
    card.add_email(Email {
        address: "ada@example.com".to_owned(),
        kind: Some(EmailKind::Work),
        preferred: true,
    })
    .unwrap()
    .add_email(Email {
        address: "ada@home.test".to_owned(),
        kind: None,
        preferred: false,
    })
    .unwrap()
    .add_phone(Phone {
        number: "+1 (415) 555-0100".to_owned(),
        kind: Some(PhoneKind::Mobile),
        preferred: true,
    })
    .unwrap()
    .add_phone(Phone {
        number: "+1-415-555-0199".to_owned(),
        kind: None,
        preferred: false,
    })
    .unwrap()
    .add_address(Address {
        street: "1 Main; St".to_owned(),
        extended: Some("Suite 2".to_owned()),
        city: "Sofia".to_owned(),
        region: "SF".to_owned(),
        postal_code: "1000".to_owned(),
        country: "BG".to_owned(),
        kind: Some(AddressKind::Work),
        preferred: true,
    })
    .unwrap()
    .add_address(Address {
        street: String::new(),
        extended: None,
        city: String::new(),
        region: String::new(),
        postal_code: String::new(),
        country: String::new(),
        kind: Some(AddressKind::Home),
        preferred: false,
    })
    .unwrap()
    .set_organization(Organization {
        name: "Rumenx".to_owned(),
        department: Some("Lab".to_owned()),
        title: Some("Engineer".to_owned()),
        role: Some("Author".to_owned()),
    })
    .unwrap()
    .add_url(Link {
        href: "https://example.com".to_owned(),
        kind: Some(LinkKind::Work),
        preferred: true,
    })
    .unwrap()
    .add_url(Link {
        href: "http://example.com/home".to_owned(),
        kind: None,
        preferred: false,
    })
    .unwrap()
    .set_photo(Photo::Uri("https://example.com/ada.jpg".to_owned()))
    .unwrap()
    .set_note("Line\nwith, commas; and \\slashes\r")
    .unwrap()
    .set_birthday(NaiveDate::from_ymd_opt(1990, 5, 1).unwrap())
    .set_anniversary(NaiveDate::from_ymd_opt(2010, 6, 2).unwrap())
    .add_property("x-workshop", "lathe")
    .unwrap();

    let text = card.to_vcard().unwrap();
    assert!(text.starts_with("BEGIN:VCARD\r\nVERSION:3.0\r\n"));
    assert!(text.contains("N:Doe;Ada;M;Dr;PhD\r\n"));
    assert!(text.contains("FN:Dr Ada M Doe PhD\r\n"));
    assert!(text.contains("EMAIL;TYPE=WORK;PREF=1:ada@example.com"));
    assert!(text.contains("EMAIL;TYPE=INTERNET:ada@home.test"));
    assert!(text.contains("TEL;TYPE=MOBILE;PREF=1:"));
    assert!(text.contains("TEL;TYPE=VOICE:"));
    assert!(text.contains("ADR;TYPE=WORK;PREF=1:;Suite 2;1 Main\\; St;Sofia;SF;1000;BG"));
    assert!(text.contains("LABEL;TYPE=WORK;PREF=1:"));
    assert!(text.contains("ADR;TYPE=HOME:;;;;;;"));
    assert!(!text.contains("LABEL:\r\n") && text.contains("ORG:Rumenx;Lab"));
    assert!(text.contains("TITLE:Engineer"));
    assert!(text.contains("ROLE:Author"));
    assert!(text.contains("URL;TYPE=WORK;PREF=1:https://example.com"));
    assert!(text.contains("URL:http://example.com/home"));
    assert!(text.contains("PHOTO;VALUE=uri:https://example.com/ada.jpg"));
    assert!(text.contains("NOTE:Line\\nwith\\, commas\\; and \\\\slashes\\r"));
    assert!(text.contains("BDAY:1990-05-01"));
    assert!(!text.contains("ANNIVERSARY"));
    assert!(text.contains("X-WORKSHOP:lathe"));
    assert!(text.ends_with("END:VCARD\r\n"));
    assert_eq!(card.version(), Version::V3);
    assert_eq!(VCARD_MIME, "text/vcard");
}

#[test]
fn version_4_writes_the_anniversary_and_folds_long_lines() {
    let mut card = VCard::new();
    card.set_version(Version::V4)
        .set_name(None, Some("Ada"), None, None, None)
        .unwrap()
        .set_anniversary(NaiveDate::from_ymd_opt(2010, 1, 1).unwrap())
        .set_photo(Photo::JpegBase64("abc+/=".to_owned()))
        .unwrap()
        .set_note(&format!("{}é", "a".repeat(69)))
        .unwrap();
    let text = card.to_vcard().unwrap();
    assert!(text.contains("VERSION:4.0"));
    assert!(text.contains("FN:Ada\r\n"));
    assert!(text.contains("ANNIVERSARY:2010-01-01"));
    assert!(text.contains("PHOTO;ENCODING=b;TYPE=JPEG:abc+/="));
    assert!(text.contains("\r\n "));
}

#[test]
fn rejects_bad_fields() {
    let mut card = VCard::new();
    assert_eq!(card.to_vcard(), Err(Error::Required("name")));
    assert_eq!(
        card.set_name(None, None, None, None, None),
        Err(Error::Required("name"))
    );
    assert_eq!(
        card.set_name(Some(" "), Some("Ada"), None, None, None),
        Err(Error::Required("family name"))
    );
    assert_eq!(
        card.set_name(Some("Doe"), Some("Ada"), Some(" "), None, None),
        Err(Error::Required("additional name"))
    );
    assert!(matches!(
        card.add_email(Email {
            address: "ada".to_owned(),
            kind: Some(EmailKind::Home),
            preferred: false,
        }),
        Err(Error::InvalidEmail(_))
    ));
    assert!(matches!(
        card.add_email(Email {
            address: " ada@example.com".to_owned(),
            kind: Some(EmailKind::Mobile),
            preferred: false,
        }),
        Err(Error::InvalidEmail(_))
    ));
    assert_eq!(
        card.add_phone(Phone {
            number: " ".to_owned(),
            kind: Some(PhoneKind::Fax),
            preferred: false,
        }),
        Err(Error::Required("phone"))
    );
    assert_eq!(
        card.add_phone(Phone {
            number: "1\n2".to_owned(),
            kind: Some(PhoneKind::Home),
            preferred: false,
        }),
        Err(Error::Required("phone"))
    );
    assert_eq!(
        card.add_address(Address {
            street: String::new(),
            extended: Some(" ".to_owned()),
            city: String::new(),
            region: String::new(),
            postal_code: String::new(),
            country: String::new(),
            kind: Some(AddressKind::Home),
            preferred: false,
        }),
        Err(Error::Required("extended address"))
    );
    assert_eq!(
        card.set_organization(Organization {
            name: " ".to_owned(),
            department: Some("Lab".to_owned()),
            title: None,
            role: None,
        }),
        Err(Error::Required("organization"))
    );
    assert_eq!(
        card.set_organization(Organization {
            name: "Rumenx".to_owned(),
            department: Some(" ".to_owned()),
            title: None,
            role: None,
        }),
        Err(Error::Required("department"))
    );
    assert!(matches!(
        card.add_url(Link {
            href: "ftp://example.com".to_owned(),
            kind: Some(LinkKind::Home),
            preferred: false,
        }),
        Err(Error::InvalidUrl { context: "URL", .. })
    ));
    assert!(matches!(
        card.add_url(Link {
            href: "notaurl".to_owned(),
            kind: Some(LinkKind::Social),
            preferred: false,
        }),
        Err(Error::InvalidUrl { .. })
    ));
    assert!(matches!(
        card.set_photo(Photo::Uri("photo".to_owned())),
        Err(Error::InvalidUrl {
            context: "photo URL",
            ..
        })
    ));
    assert_eq!(
        card.set_photo(Photo::JpegBase64("not photo!".to_owned())),
        Err(Error::InvalidPhoto)
    );
    assert_eq!(
        card.set_photo(Photo::JpegBase64(String::new())),
        Err(Error::InvalidPhoto)
    );
    assert_eq!(card.set_note(" "), Err(Error::Required("note")));
    assert!(matches!(
        card.add_property("note", "x"),
        Err(Error::InvalidProperty(_))
    ));
    assert_eq!(
        card.add_property("X-", "x"),
        Err(Error::InvalidProperty("X-".to_owned()))
    );
    assert!(matches!(
        card.add_property("X-\n", "x"),
        Err(Error::InvalidProperty(_))
    ));
    assert!(matches!(
        card.add_email(Email {
            address: "@ada".to_owned(),
            kind: None,
            preferred: false,
        }),
        Err(Error::InvalidEmail(_))
    ));
    assert!(matches!(
        card.add_email(Email {
            address: "ada@".to_owned(),
            kind: None,
            preferred: false,
        }),
        Err(Error::InvalidEmail(_))
    ));
    assert_eq!(
        card.add_property("X-OK", " "),
        Err(Error::Required("property value"))
    );
    let error = Error::InvalidEmail("ada".to_owned());
    assert!(error.to_string().contains("ada"));
    assert!(Error::InvalidPhoto.to_string().contains("photo"));
}

#[test]
fn organization_title_without_a_department_still_renders() {
    let mut card = card();
    card.set_organization(Organization {
        name: String::new(),
        department: None,
        title: Some("Engineer".to_owned()),
        role: None,
    })
    .unwrap();
    card.add_email(Email {
        address: "home@example.com".to_owned(),
        kind: Some(EmailKind::Home),
        preferred: false,
    })
    .unwrap()
    .add_email(Email {
        address: "mobile@example.com".to_owned(),
        kind: Some(EmailKind::Mobile),
        preferred: false,
    })
    .unwrap()
    .add_phone(Phone {
        number: "+1".to_owned(),
        kind: Some(PhoneKind::Work),
        preferred: false,
    })
    .unwrap()
    .add_phone(Phone {
        number: "+2".to_owned(),
        kind: Some(PhoneKind::Home),
        preferred: false,
    })
    .unwrap()
    .add_phone(Phone {
        number: "+3".to_owned(),
        kind: Some(PhoneKind::Fax),
        preferred: false,
    })
    .unwrap()
    .add_url(Link {
        href: "https://example.com/home".to_owned(),
        kind: Some(LinkKind::Home),
        preferred: false,
    })
    .unwrap()
    .add_url(Link {
        href: "https://example.com/social".to_owned(),
        kind: Some(LinkKind::Social),
        preferred: false,
    })
    .unwrap()
    .set_organization(Organization {
        name: "Rumenx".to_owned(),
        department: None,
        title: None,
        role: Some("Author".to_owned()),
    })
    .unwrap();
    let text = card.to_vcard().unwrap();
    assert!(text.contains("ROLE:Author"));
    assert!(text.contains("TYPE=HOME"));
    assert!(text.contains("TYPE=MOBILE"));
    assert!(text.contains("TYPE=FAX"));
    assert!(text.contains("TYPE=SOCIAL"));
    card.set_name(Some("Doe"), None, None, None, None).unwrap();
    assert!(card.to_vcard().unwrap().contains("FN:Doe"));
    card.add_address(Address {
        street: String::new(),
        extended: None,
        city: "Sofia".to_owned(),
        region: String::new(),
        postal_code: String::new(),
        country: String::new(),
        kind: Some(AddressKind::Postal),
        preferred: false,
    })
    .unwrap();
    assert!(card.to_vcard().unwrap().contains("ADR;TYPE=POSTAL:"));
}
