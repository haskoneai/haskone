// Imported first by tests that need a brand with a repository and a website:
// haskone has neither until its first release, so the fictional test brand
// (brands/contoso) stands in. It must run before any module reads the brand.
process.env.HASKONE_BRAND = "contoso";
