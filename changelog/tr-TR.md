# Değişiklik günlüğü

[简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [English](en-US.md) · [Español](es-ES.md) · [Deutsch](de-DE.md) · [日本語](ja-JP.md) · [한국어](ko-KR.md) · [Français](fr-FR.md) · [Русский](ru-RU.md) · **Türkçe** · [Português (Brasil)](pt-BR.md) · [עברית](he-IL.md) · [Українська](uk-UA.md) · [العربية](ar-SA.md)

Her haskone sürümündeki kullanıcının görebileceği değişiklikler. Sürümler [Anlamsal Sürümleme](https://semver.org/) kurallarına uyar. Bu dosya, [Basitleştirilmiş Çince değişiklik günlüğünden](zh-CN.md) madde madde çevrilmiştir. haskone, Argus'a dayanır; onun değişiklik günlüğü [argus/tr-TR.md](argus/tr-TR.md) dosyasındadır.

## 0.1.0 - 2026-12-25

haskone'un ilk sürümü: hızlı bir görev yöneticisi, yerel bir web sunucusu ve yapay zekâ için tek bir yer, tek bir uygulamada.

### Yeni özellikler

- **Localhost**: Apache veya Nginx, PHP ve MariaDB veya MySQL'i tek sayfadan çalıştırın; veritabanlarını, günlükleri, sorunların açıklamasını ve çözümünü görün.
- **Projeler**: Şablondan proje oluşturun veya var olan bir klasörü açın. Her projenin kendi yerel alan adı ve HTTPS'i olabilir.
- **Zekâ**: Çalışan yapay zekâ programlarını, bağlı oldukları hizmetleri, oturumlarını ve kullanılan belirteçleri gösterir. “Tüm yapay zekâyı duraklat”, haskone'un çalıştırdığı yapay zekâyı durdurur.
- **hask**: Uygulamada yapay zekâ modelleriyle sohbet edin. Modeller ücretsiz ve ücretli olarak süzülebilir; diğer araçlar da hepsini tek adresten kullanabilir.
- **Yerel yapay zekâ**: Bu bilgisayarda çalışan modelleri bulun, indirin ve yükleyin. Uygun olup olmadıkları indirmeden önce belirtilir.
- **Bilgisayar bilgileri**: Yapay zekâ uygulamalarının bu bilgisayarın işlemlerini, performansını, hizmetlerini ve yerel sunucusunu okumasını sağlar; hiçbir şeyi değiştiremezler. Varsayılan olarak kapalıdır.
- **haskone Studio**: Bir projeyi kodlama aracısıyla açın ve ayrı bir pencerede çalışın.
- **Görev yöneticisi**: İşlemler, performans, geçmiş, hizmetler, başlangıç öğeleri, masaüstü izleyicisi ve görev çubuğu izleyicisi.

### Bilinen sınırlamalar

- **Kod imzası**: Program henüz imzalı değil; bu nedenle ilk çalıştırmada Windows SmartScreen “bilinmeyen yayımcı” uyarısı gösterebilir.
