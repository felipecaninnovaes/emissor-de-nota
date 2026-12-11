//! Utilitários de texto para comparar o que o usuário digita com cadastros e listas.

/// Letra minúscula acentuada → a mesma sem acento; o resto volta como veio.
fn base_sem_acento(c: char) -> char {
    match c {
        'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
        'ú' | 'ù' | 'û' | 'ü' => 'u',
        'ç' => 'c',
        'ñ' => 'n',
        c => c,
    }
}

/// Minúsculas e sem acento: "Serviço Médico" → "servico medico". Espaços e pontuação ficam.
pub fn sem_acento_minusculo(texto: &str) -> String {
    texto
        .chars()
        .flat_map(char::to_lowercase)
        .map(base_sem_acento)
        .collect()
}

/// Só ASCII, sem acento e mantendo a caixa: "Sessão ÚNICA – 1º" → "Sessao UNICA  1". Letras
/// acentuadas perdem o acento; o que não tem equivalente em ASCII (travessão, `º`, emoji) é
/// descartado. Para arquivos de outros sistemas que não aceitam acento.
pub fn sem_acento(texto: &str) -> String {
    texto
        .chars()
        .filter_map(|c| {
            if c.is_ascii() {
                return Some(c);
            }
            let mut minusculas = c.to_lowercase();
            let (Some(m), None) = (minusculas.next(), minusculas.next()) else {
                return None;
            };
            let base = base_sem_acento(m);
            if !base.is_ascii() {
                return None;
            }
            Some(if c.is_uppercase() {
                base.to_ascii_uppercase()
            } else {
                base
            })
        })
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn tira_acentos_e_caixa_alta() {
        assert_eq!(sem_acento_minusculo("SERVIÇO Médico Ótico"), "servico medico otico");
        assert_eq!(sem_acento_minusculo("Àèìòü Ñ"), "aeiou n");
    }

    #[test]
    fn sem_acento_mantem_a_caixa_e_descarta_o_que_nao_e_ascii() {
        assert_eq!(
            sem_acento("Sessão ÚNICA de Fonoaudiologia"),
            "Sessao UNICA de Fonoaudiologia"
        );
        assert_eq!(sem_acento("Ação – 1º lugar 😀"), "Acao  1 lugar ");
        assert!(sem_acento("Çàñ ß ŒÆ").is_ascii());
    }
}
