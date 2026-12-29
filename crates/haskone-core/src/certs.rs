//! The local certificate authority and the certificate of each site
//! (docs/project/phase-1-plan.md, sections 6 and 13).
//!
//! The authority is created once per stack folder. Its name constraints
//! limit it to `.localhost` and the reserved local domains a stack can use
//! (`sites::DOMAINS`: `.test`, `.internal`, `.home.arpa`) and forbid IP
//! addresses, so even a stolen key could not vouch for a real website. Its
//! private key never leaves the stack folder. An authority made before a
//! domain was allowed cannot vouch for it: picking that domain retires it
//! (`ssl/retired/`, its certificate only, so `untrust` can still remove it)
//! for a new one.

use std::fs;
use std::path::{Path, PathBuf};

use rcgen::{
    BasicConstraints, CertificateParams, CidrSubnet, DistinguishedName, DnType,
    ExtendedKeyUsagePurpose, GeneralSubtree, IsCa, Issuer, KeyPair, KeyUsagePurpose,
    NameConstraints,
};
use time::{Duration, OffsetDateTime};

/// Browsers refuse server certificates valid for longer than 398 days.
const SITE_DAYS: i64 = 397;
/// A site certificate this close to expiry is issued again.
const RENEW_DAYS: i64 = 30;
const AUTHORITY_YEARS: i64 = 10;

pub struct Authority {
    pub cert_path: PathBuf,
    cert_pem: String,
    der: Vec<u8>,
    key: KeyPair,
}

/// The files of one site's certificate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SiteCert {
    pub cert: PathBuf,
    pub key: PathBuf,
}

fn failed(what: &str) -> impl Fn(rcgen::Error) -> String + '_ {
    move |e| format!("{what}: {e}")
}

impl Authority {
    /// The authority in `ssl/ca`, made on first use; one that cannot vouch
    /// for `domain` is moved to `ssl/retired/` (its key deleted) and a new
    /// one made.
    pub fn load_for(ssl: &Path, owner: &str, domain: &str) -> Result<Self, String> {
        let dir = ssl.join("ca");
        let authority = Self::load_or_create_with(&dir, owner, domain)?;
        if authority.permits(domain) {
            return Ok(authority);
        }
        let retired = ssl
            .join("retired")
            .join(format!("ca-{}", crate::now_utc().replace([':', ' '], "-")));
        fs::create_dir_all(&retired)
            .map_err(|e| format!("cannot create {}: {e}", retired.display()))?;
        fs::rename(&authority.cert_path, retired.join("ca.crt"))
            .map_err(|e| format!("cannot retire the old authority: {e}"))?;
        let _ = fs::remove_file(dir.join("ca.key"));
        Self::load_or_create_with(&dir, owner, domain)
    }

    /// The certificates of the authorities retired, for `untrust`.
    pub fn retired(ssl: &Path) -> Vec<Vec<u8>> {
        let Ok(entries) = fs::read_dir(ssl.join("retired")) else {
            return Vec::new();
        };
        entries
            .flatten()
            .filter_map(|e| fs::read_to_string(e.path().join("ca.crt")).ok())
            .filter_map(|pem| pem_der(&pem))
            .collect()
    }

    /// The certificate of the authority in `ssl/ca` when there is one that
    /// can vouch for `domain`, read without making one: what a page shows
    /// trust for before the server's next start.
    pub fn existing(ssl: &Path, domain: &str) -> Option<Vec<u8>> {
        let pem = fs::read_to_string(ssl.join("ca").join("ca.crt")).ok()?;
        pem_der(&pem).filter(|der| der_permits(der, domain))
    }

    /// Whether its name constraints let it vouch for names under `domain`.
    pub fn permits(&self, domain: &str) -> bool {
        der_permits(&self.der, domain)
    }
}

/// Whether the name constraints of the authority `der` let it vouch for
/// names under `domain`.
fn der_permits(der: &[u8], domain: &str) -> bool {
    {
        use x509_parser::extensions::GeneralName;
        use x509_parser::prelude::{FromDer, X509Certificate};
        let Ok((_, cert)) = X509Certificate::from_der(der) else {
            return false;
        };
        let Ok(Some(constraints)) = cert.name_constraints() else {
            return true;
        };
        constraints
            .value
            .permitted_subtrees
            .as_ref()
            .is_none_or(|subtrees| {
                subtrees.iter().any(|s| match &s.base {
                    GeneralName::DNSName(base) => {
                        domain == *base || domain.ends_with(&format!(".{base}"))
                    }
                    _ => false,
                })
            })
    }
}

impl Authority {
    /// Loads the authority from `dir`, creating it on first use. `owner`
    /// names it in certificate viewers, for example "haskone".
    pub fn load_or_create(dir: &Path, owner: &str) -> Result<Self, String> {
        Self::load_or_create_with(dir, owner, crate::sites::DEFAULT_DOMAIN)
    }

    /// `load_or_create`, a new authority also permitting `domain` when it
    /// is a custom one (`sites::valid_domain`) outside `sites::DOMAINS`.
    fn load_or_create_with(dir: &Path, owner: &str, domain: &str) -> Result<Self, String> {
        let cert_path = dir.join("ca.crt");
        let key_path = dir.join("ca.key");
        if cert_path.is_file() && key_path.is_file() {
            let cert_pem = fs::read_to_string(&cert_path)
                .map_err(|e| format!("cannot read {}: {e}", cert_path.display()))?;
            let key_pem = fs::read_to_string(&key_path)
                .map_err(|e| format!("cannot read {}: {e}", key_path.display()))?;
            let key =
                KeyPair::from_pem(&key_pem).map_err(failed("the authority's key does not load"))?;
            let der = pem_der(&cert_pem)
                .ok_or_else(|| format!("{} is not a certificate", cert_path.display()))?;
            return Ok(Self {
                cert_path,
                cert_pem,
                der,
                key,
            });
        }
        let now = OffsetDateTime::now_utc();
        let mut params = CertificateParams::default();
        let mut name = DistinguishedName::new();
        // The creation time keeps authorities of several stacks or machines apart.
        let stamp = crate::now_utc();
        name.push(
            DnType::CommonName,
            format!("{owner} development CA {stamp}"),
        );
        name.push(
            DnType::OrganizationName,
            format!("{owner} local development"),
        );
        params.distinguished_name = name;
        params.is_ca = IsCa::Ca(BasicConstraints::Constrained(0));
        params.key_usages = vec![
            KeyUsagePurpose::KeyCertSign,
            KeyUsagePurpose::CrlSign,
            KeyUsagePurpose::DigitalSignature,
        ];
        params.name_constraints = Some(NameConstraints {
            permitted_subtrees: std::iter::once(crate::sites::LOCALHOST)
                .chain(crate::sites::DOMAINS)
                .chain(
                    (crate::sites::valid_domain(domain)
                        && !crate::sites::DOMAINS
                            .iter()
                            .any(|d| domain == *d || domain.ends_with(&format!(".{d}"))))
                    .then_some(domain),
                )
                .map(|s| GeneralSubtree::DnsName(s.to_owned()))
                .collect(),
            excluded_subtrees: vec![
                GeneralSubtree::IpAddress(CidrSubnet::V4([0; 4], [0; 4])),
                GeneralSubtree::IpAddress(CidrSubnet::V6([0; 16], [0; 16])),
            ],
        });
        params.not_before = now - Duration::days(1);
        params.not_after = now + Duration::days(365 * AUTHORITY_YEARS);
        let key = KeyPair::generate().map_err(failed("cannot make the authority's key"))?;
        let cert = params
            .self_signed(&key)
            .map_err(failed("cannot make the authority"))?;
        fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
        // The key first: a certificate without its key would be useless.
        fs::write(&key_path, key.serialize_pem())
            .map_err(|e| format!("cannot write {}: {e}", key_path.display()))?;
        fs::write(&cert_path, cert.pem())
            .map_err(|e| format!("cannot write {}: {e}", cert_path.display()))?;
        Ok(Self {
            cert_path,
            cert_pem: cert.pem(),
            der: cert.der().to_vec(),
            key,
        })
    }

    /// The authority's certificate in DER, as trust stores take it.
    pub fn der(&self) -> &[u8] {
        &self.der
    }

    /// Makes sure `dir/<site>.crt` covers `names`, is signed by this
    /// authority and is not about to expire; issues it again otherwise.
    pub fn ensure_site(
        &self,
        dir: &Path,
        site: &str,
        names: &[String],
    ) -> Result<SiteCert, String> {
        let files = SiteCert {
            cert: dir.join(format!("{site}.crt")),
            key: dir.join(format!("{site}.key")),
        };
        if files.key.is_file()
            && let Ok(pem) = fs::read_to_string(&files.cert)
            && self.still_good(&pem, names)
        {
            return Ok(files);
        }
        let now = OffsetDateTime::now_utc();
        let mut params =
            CertificateParams::new(names.to_vec()).map_err(failed("a site name is not valid"))?;
        let mut name = DistinguishedName::new();
        name.push(
            DnType::CommonName,
            names.first().cloned().unwrap_or_default(),
        );
        params.distinguished_name = name;
        params.is_ca = IsCa::ExplicitNoCa;
        params.key_usages = vec![KeyUsagePurpose::DigitalSignature];
        params.extended_key_usages = vec![ExtendedKeyUsagePurpose::ServerAuth];
        params.use_authority_key_identifier_extension = true;
        params.not_before = now - Duration::days(1);
        params.not_after = now + Duration::days(SITE_DAYS);
        let issuer = Issuer::from_ca_cert_pem(&self.cert_pem, &self.key)
            .map_err(failed("the authority does not load"))?;
        let key = KeyPair::generate().map_err(failed("cannot make a site key"))?;
        let cert = params
            .signed_by(&key, &issuer)
            .map_err(failed("cannot sign the site certificate"))?;
        fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
        fs::write(&files.key, key.serialize_pem())
            .map_err(|e| format!("cannot write {}: {e}", files.key.display()))?;
        fs::write(&files.cert, cert.pem())
            .map_err(|e| format!("cannot write {}: {e}", files.cert.display()))?;
        Ok(files)
    }

    fn still_good(&self, pem: &str, names: &[String]) -> bool {
        use x509_parser::prelude::{FromDer, X509Certificate};
        let (Some(der), Ok((_, authority))) = (pem_der(pem), X509Certificate::from_der(&self.der))
        else {
            return false;
        };
        let Ok((_, cert)) = X509Certificate::from_der(&der) else {
            return false;
        };
        if cert.issuer().as_raw() != authority.subject().as_raw() {
            return false;
        }
        let renew_at = OffsetDateTime::now_utc() + Duration::days(RENEW_DAYS);
        if cert.validity().not_after.timestamp() < renew_at.unix_timestamp() {
            return false;
        }
        let mut have: Vec<String> = match cert.subject_alternative_name() {
            Ok(Some(san)) => san
                .value
                .general_names
                .iter()
                .filter_map(|n| match n {
                    x509_parser::extensions::GeneralName::DNSName(d) => Some((*d).to_owned()),
                    _ => None,
                })
                .collect(),
            _ => return false,
        };
        let mut want = names.to_vec();
        have.sort();
        want.sort();
        have == want
    }
}

fn pem_der(pem: &str) -> Option<Vec<u8>> {
    let (_, parsed) = x509_parser::pem::parse_x509_pem(pem.as_bytes()).ok()?;
    Some(parsed.contents)
}

#[cfg(test)]
mod tests {
    use x509_parser::prelude::{FromDer, X509Certificate};

    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("haskone-certs-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    fn names(site: &str) -> Vec<String> {
        vec![
            format!("{site}.test"),
            format!("*.{site}.test"),
            format!("{site}.localhost"),
        ]
    }

    #[test]
    fn creates_a_constrained_authority_once() {
        let dir = scratch("ca");
        let first = Authority::load_or_create(&dir, "haskone").unwrap();
        let again = Authority::load_or_create(&dir, "haskone").unwrap();
        assert_eq!(first.der(), again.der());
        let (_, cert) = X509Certificate::from_der(first.der()).unwrap();
        assert!(cert.is_ca());
        let constraints = cert.name_constraints().unwrap().unwrap().value;
        let permitted = constraints.permitted_subtrees.as_ref().unwrap();
        assert_eq!(permitted.len(), 1 + crate::sites::DOMAINS.len());
        assert!(constraints.excluded_subtrees.is_some());
        for domain in crate::sites::DOMAINS {
            assert!(first.permits(domain), "{domain}");
        }
        assert!(!first.permits("com"));
        let _ = fs::remove_dir_all(dir);
    }

    /// An authority as earlier versions made it: `.test` and `.localhost`.
    fn old_authority(dir: &Path) {
        let mut params = CertificateParams::default();
        params.is_ca = IsCa::Ca(BasicConstraints::Constrained(0));
        params.name_constraints = Some(NameConstraints {
            permitted_subtrees: vec![
                GeneralSubtree::DnsName("test".into()),
                GeneralSubtree::DnsName("localhost".into()),
            ],
            excluded_subtrees: Vec::new(),
        });
        let key = KeyPair::generate().unwrap();
        let cert = params.self_signed(&key).unwrap();
        fs::create_dir_all(dir).unwrap();
        fs::write(dir.join("ca.key"), key.serialize_pem()).unwrap();
        fs::write(dir.join("ca.crt"), cert.pem()).unwrap();
    }

    #[test]
    fn an_authority_that_cannot_vouch_for_the_domain_is_retired() {
        let ssl = scratch("retire");
        old_authority(&ssl.join("ca"));
        let old = Authority::load_for(&ssl, "haskone", "test").unwrap();
        assert!(old.permits("test") && !old.permits("internal"));
        assert!(Authority::retired(&ssl).is_empty());
        let new = Authority::load_for(&ssl, "haskone", "internal").unwrap();
        assert!(new.permits("internal"));
        assert_ne!(new.der(), old.der());
        let retired = Authority::retired(&ssl);
        assert_eq!(retired, [old.der().to_vec()]);
        // Only its certificate is kept, for untrust.
        let folder = fs::read_dir(ssl.join("retired"))
            .unwrap()
            .next()
            .unwrap()
            .unwrap();
        assert!(!folder.path().join("ca.key").exists());
        let _ = fs::remove_dir_all(ssl);
    }

    #[test]
    fn a_custom_domain_gets_an_authority_that_permits_it_and_no_more() {
        let ssl = scratch("custom");
        let standard = Authority::load_for(&ssl, "Contoso", "test").unwrap();
        assert!(!standard.permits("acme"));
        let custom = Authority::load_for(&ssl, "Contoso", "acme").unwrap();
        assert!(custom.permits("acme") && custom.permits("test") && !custom.permits("com"));
        assert_eq!(Authority::retired(&ssl), [standard.der().to_vec()]);
        // A name under a standard domain needs no new authority.
        let under = Authority::load_for(&ssl, "Contoso", "shop.test").unwrap();
        assert_eq!(under.der(), custom.der());
        // Read without making one: none for a domain it cannot vouch for.
        assert_eq!(
            Authority::existing(&ssl, "acme").as_deref(),
            Some(custom.der())
        );
        assert!(Authority::existing(&ssl, "other").is_none());
        let _ = fs::remove_dir_all(ssl);
    }

    #[test]
    fn issues_a_site_certificate_and_reuses_it() {
        let dir = scratch("site");
        let authority = Authority::load_or_create(&dir.join("ca"), "haskone").unwrap();
        let files = authority
            .ensure_site(&dir.join("sites"), "hello", &names("hello"))
            .unwrap();
        let first = fs::read(&files.cert).unwrap();
        let (_, ca) = X509Certificate::from_der(authority.der()).unwrap();
        let der = pem_der(&String::from_utf8_lossy(&first)).unwrap();
        let (_, cert) = X509Certificate::from_der(&der).unwrap();
        assert_eq!(cert.issuer().as_raw(), ca.subject().as_raw());
        assert!(!cert.is_ca());
        // Signed by the authority's key.
        assert!(cert.verify_signature(Some(ca.public_key())).is_ok());
        let days = (cert.validity().not_after.timestamp() - cert.validity().not_before.timestamp())
            / 86_400;
        assert!(days <= 398);
        // Same names: the file stays. New names: issued again.
        authority
            .ensure_site(&dir.join("sites"), "hello", &names("hello"))
            .unwrap();
        assert_eq!(fs::read(&files.cert).unwrap(), first);
        let mut more = names("hello");
        more.push("*.hello.localhost".into());
        authority
            .ensure_site(&dir.join("sites"), "hello", &more)
            .unwrap();
        assert_ne!(fs::read(&files.cert).unwrap(), first);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_new_authority_replaces_old_site_certificates() {
        let dir = scratch("renew");
        let old = Authority::load_or_create(&dir.join("old"), "haskone").unwrap();
        let files = old
            .ensure_site(&dir.join("sites"), "hello", &names("hello"))
            .unwrap();
        let first = fs::read(&files.cert).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(1100));
        let new = Authority::load_or_create(&dir.join("new"), "haskone").unwrap();
        new.ensure_site(&dir.join("sites"), "hello", &names("hello"))
            .unwrap();
        assert_ne!(fs::read(&files.cert).unwrap(), first);
        let _ = fs::remove_dir_all(dir);
    }
}
