use chrono::NaiveDate;
use url::Url;

use crate::error::Error;

/// Media type for a vCard file.
pub const VCARD_MIME: &str = "text/vcard";

/// vCard specification version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Version {
    /// vCard 3.0. This is the default.
    V3,
    /// vCard 4.0. Required before an anniversary is written.
    V4,
}

impl Version {
    fn as_str(self) -> &'static str {
        match self {
            Self::V3 => "3.0",
            Self::V4 => "4.0",
        }
    }
}

/// Where an email address is used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmailKind {
    /// An internet mailbox. This is the default.
    Internet,
    /// A work mailbox.
    Work,
    /// A home mailbox.
    Home,
    /// A mobile mailbox.
    Mobile,
}

impl EmailKind {
    fn as_str(self) -> &'static str {
        match self {
            Self::Internet => "INTERNET",
            Self::Work => "WORK",
            Self::Home => "HOME",
            Self::Mobile => "MOBILE",
        }
    }
}

/// Where a phone number is used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhoneKind {
    /// A voice number. This is the default.
    Voice,
    /// A work number.
    Work,
    /// A home number.
    Home,
    /// A mobile number.
    Mobile,
    /// A fax number.
    Fax,
}

impl PhoneKind {
    fn as_str(self) -> &'static str {
        match self {
            Self::Voice => "VOICE",
            Self::Work => "WORK",
            Self::Home => "HOME",
            Self::Mobile => "MOBILE",
            Self::Fax => "FAX",
        }
    }
}

/// Where an address is used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddressKind {
    /// A work address.
    Work,
    /// A home address.
    Home,
    /// A postal address.
    Postal,
}

impl AddressKind {
    fn as_str(self) -> &'static str {
        match self {
            Self::Work => "WORK",
            Self::Home => "HOME",
            Self::Postal => "POSTAL",
        }
    }
}

/// Where a URL is used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkKind {
    /// A work URL.
    Work,
    /// A home URL.
    Home,
    /// A social profile URL.
    Social,
}

impl LinkKind {
    fn as_str(self) -> &'static str {
        match self {
            Self::Work => "WORK",
            Self::Home => "HOME",
            Self::Social => "SOCIAL",
        }
    }
}

/// An email address.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Email {
    /// Mailbox address.
    pub address: String,
    /// Mailbox kind. `None` is written as `INTERNET`.
    pub kind: Option<EmailKind>,
    /// Whether this is the preferred mailbox.
    pub preferred: bool,
}

/// A telephone number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Phone {
    /// The number, as the caller wants it displayed.
    pub number: String,
    /// Number kind. `None` is written as `VOICE`.
    pub kind: Option<PhoneKind>,
    /// Whether this is the preferred number.
    pub preferred: bool,
}

/// A postal address.
///
/// The extended street is the apartment, suite, or similar second line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Address {
    /// Street.
    pub street: String,
    /// Apartment, suite, or other extended street.
    pub extended: Option<String>,
    /// City or locality.
    pub city: String,
    /// State, region, or province.
    pub region: String,
    /// Postal code.
    pub postal_code: String,
    /// Country.
    pub country: String,
    /// Address kind.
    pub kind: Option<AddressKind>,
    /// Whether this is the preferred address.
    pub preferred: bool,
}

/// An organization and the person's role in it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Organization {
    /// Organization name.
    pub name: String,
    /// Department.
    pub department: Option<String>,
    /// Job title.
    pub title: Option<String>,
    /// Role.
    pub role: Option<String>,
}

/// A URL on the card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    /// Absolute `http` or `https` URL.
    pub href: String,
    /// URL kind.
    pub kind: Option<LinkKind>,
    /// Whether this is the preferred URL.
    pub preferred: bool,
}

/// A photo stored as a URI or as JPEG base64.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Photo {
    /// An absolute `http` or `https` image URL.
    Uri(String),
    /// Base64-encoded JPEG bytes, without a `data:` prefix.
    JpegBase64(String),
}

/// A vCard document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VCard {
    version: Version,
    family: String,
    given: String,
    additional: Option<String>,
    prefix: Option<String>,
    suffix: Option<String>,
    emails: Vec<Email>,
    phones: Vec<Phone>,
    addresses: Vec<Address>,
    organization: Organization,
    urls: Vec<Link>,
    photo: Option<Photo>,
    note: Option<String>,
    birthday: Option<NaiveDate>,
    anniversary: Option<NaiveDate>,
    custom: Vec<(String, String)>,
}

impl Default for VCard {
    fn default() -> Self {
        Self::new()
    }
}

impl VCard {
    /// Create an empty vCard 3.0.
    pub fn new() -> Self {
        Self {
            version: Version::V3,
            family: String::new(),
            given: String::new(),
            additional: None,
            prefix: None,
            suffix: None,
            emails: Vec::new(),
            phones: Vec::new(),
            addresses: Vec::new(),
            organization: Organization::default(),
            urls: Vec::new(),
            photo: None,
            note: None,
            birthday: None,
            anniversary: None,
            custom: Vec::new(),
        }
    }

    /// Select vCard 3.0 or 4.0.
    pub fn set_version(&mut self, version: Version) -> &mut Self {
        self.version = version;
        self
    }

    /// The selected version.
    pub fn version(&self) -> Version {
        self.version
    }

    /// Set the name. A family name or a given name is required.
    ///
    /// # Examples
    ///
    /// ```
    /// use rumenx_vcard::VCard;
    ///
    /// let mut card = VCard::new();
    /// card.set_name(Some("Doe"), Some("Ada"), None, None, None).unwrap();
    /// assert!(card.to_vcard().unwrap().contains("FN:Ada Doe"));
    /// ```
    pub fn set_name(
        &mut self,
        family: Option<&str>,
        given: Option<&str>,
        additional: Option<&str>,
        prefix: Option<&str>,
        suffix: Option<&str>,
    ) -> Result<&mut Self, Error> {
        let family = optional_text(family, "family name")?;
        let given = optional_text(given, "given name")?;
        if family.is_empty() && given.is_empty() {
            return Err(Error::Required("name"));
        }
        self.family = family;
        self.given = given;
        self.additional = optional_some(additional, "additional name")?;
        self.prefix = optional_some(prefix, "name prefix")?;
        self.suffix = optional_some(suffix, "name suffix")?;
        Ok(self)
    }

    /// Add an email address.
    pub fn add_email(&mut self, email: Email) -> Result<&mut Self, Error> {
        validate_email(&email.address)?;
        self.emails.push(email);
        Ok(self)
    }

    /// Add a phone number.
    pub fn add_phone(&mut self, phone: Phone) -> Result<&mut Self, Error> {
        require_text(&phone.number, "phone")?;
        if phone.number.chars().any(|ch| ch.is_control()) {
            return Err(Error::Required("phone"));
        }
        self.phones.push(phone);
        Ok(self)
    }

    /// Add a postal address.
    pub fn add_address(&mut self, address: Address) -> Result<&mut Self, Error> {
        if let Some(extended) = &address.extended {
            require_text(extended, "extended address")?;
        }
        self.addresses.push(address);
        Ok(self)
    }

    /// Set the organization. The name is required when a department, title, or role is set.
    pub fn set_organization(&mut self, organization: Organization) -> Result<&mut Self, Error> {
        if organization.name.trim().is_empty() && organization.department.is_some() {
            return Err(Error::Required("organization"));
        }
        if let Some(department) = &organization.department {
            require_text(department, "department")?;
        }
        if let Some(title) = &organization.title {
            require_text(title, "title")?;
        }
        if let Some(role) = &organization.role {
            require_text(role, "role")?;
        }
        if !organization.name.trim().is_empty() {
            require_text(&organization.name, "organization")?;
        }
        self.organization = organization;
        Ok(self)
    }

    /// Add a URL.
    pub fn add_url(&mut self, url_value: Link) -> Result<&mut Self, Error> {
        validate_http(&url_value.href, "URL")?;
        self.urls.push(url_value);
        Ok(self)
    }

    /// Set the photo.
    pub fn set_photo(&mut self, photo: Photo) -> Result<&mut Self, Error> {
        match &photo {
            Photo::Uri(href) => validate_http(href, "photo URL")?,
            Photo::JpegBase64(data) => {
                if data.is_empty()
                    || !data
                        .chars()
                        .all(|ch| ch.is_ascii_alphanumeric() || ch == '+' || ch == '/' || ch == '=')
                {
                    return Err(Error::InvalidPhoto);
                }
            }
        }
        self.photo = Some(photo);
        Ok(self)
    }

    /// Set a note.
    pub fn set_note(&mut self, note: &str) -> Result<&mut Self, Error> {
        self.note = Some(require_owned(note, "note")?);
        Ok(self)
    }

    /// Set the birthday.
    pub fn set_birthday(&mut self, birthday: NaiveDate) -> &mut Self {
        self.birthday = Some(birthday);
        self
    }

    /// Set the anniversary. It is written only for [`Version::V4`].
    pub fn set_anniversary(&mut self, anniversary: NaiveDate) -> &mut Self {
        self.anniversary = Some(anniversary);
        self
    }

    /// Add an `X-` property.
    pub fn add_property(&mut self, name: &str, value: &str) -> Result<&mut Self, Error> {
        let name = name.trim().to_ascii_uppercase();
        if !name.starts_with("X-") || name.len() < 3 || name.chars().any(|ch| ch.is_control()) {
            return Err(Error::InvalidProperty(name));
        }
        self.custom
            .push((name, require_owned(value, "property value")?));
        Ok(self)
    }

    /// Render the vCard. Lines use CRLF and fold at 75 octets.
    pub fn to_vcard(&self) -> Result<String, Error> {
        if self.family.is_empty() && self.given.is_empty() {
            return Err(Error::Required("name"));
        }
        let mut lines = vec![
            "BEGIN:VCARD".to_owned(),
            format!("VERSION:{}", self.version.as_str()),
            format!(
                "N:{};{};{};{};{}",
                escape(&self.family),
                escape(&self.given),
                escape(self.additional.as_deref().unwrap_or("")),
                escape(self.prefix.as_deref().unwrap_or("")),
                escape(self.suffix.as_deref().unwrap_or(""))
            ),
            format!("FN:{}", escape(&formatted_name(self))),
        ];
        for email in &self.emails {
            lines.push(typed_line(
                "EMAIL",
                email.kind.unwrap_or(EmailKind::Internet).as_str(),
                email.preferred,
                &email.address,
            ));
        }
        for phone in &self.phones {
            lines.push(typed_line(
                "TEL",
                phone.kind.unwrap_or(PhoneKind::Voice).as_str(),
                phone.preferred,
                &phone.number,
            ));
        }
        for address in &self.addresses {
            let kind = address.kind.map(AddressKind::as_str);
            lines.push(optional_typed_line(
                "ADR",
                kind,
                address.preferred,
                &structured_address(address),
            ));
            let label = formatted_address(address);
            if !label.is_empty() {
                lines.push(optional_typed_line(
                    "LABEL",
                    kind,
                    address.preferred,
                    &escape(&label),
                ));
            }
        }
        if !self.organization.name.is_empty() {
            let mut org = escape(&self.organization.name);
            if let Some(department) = &self.organization.department {
                org.push(';');
                org.push_str(&escape(department));
            }
            lines.push(format!("ORG:{org}"));
        }
        if let Some(title) = &self.organization.title {
            lines.push(format!("TITLE:{}", escape(title)));
        }
        if let Some(role) = &self.organization.role {
            lines.push(format!("ROLE:{}", escape(role)));
        }
        for url_value in &self.urls {
            lines.push(optional_typed_line(
                "URL",
                url_value.kind.map(LinkKind::as_str),
                url_value.preferred,
                &escape(&url_value.href),
            ));
        }
        if let Some(photo) = &self.photo {
            lines.push(match photo {
                Photo::Uri(href) => format!("PHOTO;VALUE=uri:{href}"),
                Photo::JpegBase64(data) => format!("PHOTO;ENCODING=b;TYPE=JPEG:{data}"),
            });
        }
        if let Some(note) = &self.note {
            lines.push(format!("NOTE:{}", escape(note)));
        }
        if let Some(birthday) = self.birthday {
            lines.push(format!("BDAY:{}", birthday.format("%Y-%m-%d")));
        }
        if self.version == Version::V4 {
            if let Some(anniversary) = self.anniversary {
                lines.push(format!("ANNIVERSARY:{}", anniversary.format("%Y-%m-%d")));
            }
        }
        for (name, value) in &self.custom {
            lines.push(format!("{name}:{}", escape(value)));
        }
        lines.push("END:VCARD".to_owned());
        Ok(lines
            .into_iter()
            .map(|line| format!("{}\r\n", fold_line(&line)))
            .collect())
    }
}

fn formatted_name(card: &VCard) -> String {
    [
        card.prefix.as_deref(),
        Some(card.given.as_str()).filter(|value| !value.is_empty()),
        card.additional.as_deref(),
        Some(card.family.as_str()).filter(|value| !value.is_empty()),
        card.suffix.as_deref(),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" ")
}

fn structured_address(address: &Address) -> String {
    [
        "",
        &escape(address.extended.as_deref().unwrap_or("")),
        &escape(&address.street),
        &escape(&address.city),
        &escape(&address.region),
        &escape(&address.postal_code),
        &escape(&address.country),
    ]
    .join(";")
}

fn formatted_address(address: &Address) -> String {
    let mut parts = Vec::new();
    if !address.street.is_empty() {
        parts.push(address.street.clone());
    }
    if let Some(extended) = &address.extended {
        parts.push(extended.clone());
    }
    let mut city = address.city.clone();
    if !address.region.is_empty() {
        if !city.is_empty() {
            city.push_str(", ");
        }
        city.push_str(&address.region);
    }
    if !city.is_empty() {
        parts.push(city);
    }
    if !address.postal_code.is_empty() {
        parts.push(address.postal_code.clone());
    }
    if !address.country.is_empty() {
        parts.push(address.country.clone());
    }
    parts.join("\n")
}

fn typed_line(name: &str, kind: &str, preferred: bool, value: &str) -> String {
    let mut line = format!("{name};TYPE={kind}");
    if preferred {
        line.push_str(";PREF=1");
    }
    line.push(':');
    line.push_str(&escape(value));
    line
}

fn optional_typed_line(name: &str, kind: Option<&str>, preferred: bool, value: &str) -> String {
    let mut line = name.to_owned();
    if let Some(kind) = kind {
        line.push_str(";TYPE=");
        line.push_str(kind);
    }
    if preferred {
        line.push_str(";PREF=1");
    }
    line.push(':');
    line.push_str(value);
    line
}

fn escape(value: &str) -> String {
    let mut out = String::new();
    for ch in value.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            ',' => out.push_str("\\,"),
            ';' => out.push_str("\\;"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            _ => out.push(ch),
        }
    }
    out
}

fn fold_line(line: &str) -> String {
    let bytes = line.as_bytes();
    if bytes.len() <= 75 {
        return line.to_owned();
    }
    let mut parts = Vec::new();
    let mut offset = 0;
    let mut limit = 75;
    while offset < bytes.len() {
        let mut take = limit.min(bytes.len() - offset);
        if offset + take < bytes.len() {
            while take > 0 && bytes[offset + take] & 0xC0 == 0x80 {
                take -= 1;
            }
        }
        parts.push(&line[offset..offset + take]);
        offset += take;
        limit = 74;
    }
    parts.join("\r\n ")
}

fn require_text(value: &str, context: &'static str) -> Result<(), Error> {
    if value.trim().is_empty() {
        Err(Error::Required(context))
    } else {
        Ok(())
    }
}

fn require_owned(value: &str, context: &'static str) -> Result<String, Error> {
    require_text(value, context)?;
    Ok(value.to_owned())
}

fn optional_text(value: Option<&str>, context: &'static str) -> Result<String, Error> {
    match value {
        Some(text) => {
            require_text(text, context)?;
            Ok(text.to_owned())
        }
        None => Ok(String::new()),
    }
}

fn optional_some(value: Option<&str>, context: &'static str) -> Result<Option<String>, Error> {
    match value {
        Some(text) => Ok(Some(require_owned(text, context)?)),
        None => Ok(None),
    }
}

fn validate_email(value: &str) -> Result<(), Error> {
    let invalid = !value.contains('@')
        || value.chars().any(char::is_whitespace)
        || value.starts_with('@')
        || value.ends_with('@');
    if invalid {
        Err(Error::InvalidEmail(value.to_owned()))
    } else {
        Ok(())
    }
}

fn validate_http(value: &str, context: &'static str) -> Result<(), Error> {
    let url = Url::parse(value).map_err(|_| Error::InvalidUrl {
        context,
        value: value.to_owned(),
    })?;
    if url.scheme() == "http" || url.scheme() == "https" {
        Ok(())
    } else {
        Err(Error::InvalidUrl {
            context,
            value: value.to_owned(),
        })
    }
}
