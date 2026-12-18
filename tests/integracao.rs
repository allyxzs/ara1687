use ara1687::{compute, grafico_svg, resultado_json, COR, KIND, NOME, PADRAO, PAGINA_HTML};

#[test]
fn demo_value() {
    let (v, p) = compute(KIND, PADRAO[0], PADRAO[1], PADRAO[2]);
    let esperado: f64 = 0.03305555555555555; assert!((v - esperado).abs() <= esperado.abs() * 1e-9 + 1e-9, "{}", v);
    assert_eq!(p.len(), 3);
}
#[test]
fn grafico_deterministic() {
    assert_eq!(grafico_svg(NOME, COR, KIND, PADRAO), grafico_svg(NOME, COR, KIND, PADRAO));
}
#[test]
fn trilingual_page() {
    for s in ["\"en\"", "\"pt\"", "\"es\"", "data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"", "localStorage"] {
        assert!(PAGINA_HTML.contains(s), "missing {}", s);
    }
    // same i18n key count per language (title/subtitle/... markers)
    for key in ["\"title\":", "\"calculate\":", "\"resultLabel\":", "\"part0\":"] {
        assert_eq!(PAGINA_HTML.matches(key).count(), 3, "key {}", key);
    }
}
#[test]
fn readmes_cross_link() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let t = std::fs::read_to_string(f).unwrap();
        assert!(t.contains("README.pt-BR.md") && t.contains("README.es.md"), "{}", f);
    }
}
#[test]
fn resultado_json_shape() {
    let j = resultado_json(PADRAO[0], PADRAO[1], PADRAO[2]);
    assert!(j.contains("\"value\"") && j.contains("\"ara1687\""));
}
