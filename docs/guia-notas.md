# Notas do guia de Any% (DieselR8) — https://youtu.be/6woGQaAKlgE

Fonte: resumo do Gemini e transcrição automática enviados pelo usuário em 25/12/2026 (o vídeo não abre na nuvem).
São dicas de um jogador humano; cada uma precisa ser conferida no motor antes de entrar no TAS.

## Regras e truques gerais
- Any% começa de um arquivo novo (New Game).
- **Tecla R ao entrar no castelo**: reinicia a fase, a câmera vai ao trabuco sem o atraso de 1 s e a janela de
  "novo projétil" não aparece. *Conferido no motor: o disparo passa a ser aceito 38 quadros antes.*
- **Saída antecipada**: logo depois que o último inimigo morre, clicar no botão do mapa (o "quadrado") e confirmar,
  em vez de esperar a janela de vitória. Sair antes da última morte não conta o castelo. *Bate com o código
  (`handleGameComplete` grava o castelo na hora; a janela só vem 1000 ms depois). Falta testar no motor.*
- Qualidade baixa reduz o lag no Flash de verdade. No motor não há lag: 40 quadros = 1 s.
- Trocar de projétil: dá para clicar direto na roda antes de disparar.

## Ordem e estratégia por região (como o guia faz)
1. **Bonian Island** (a mais longa): libera pedra, ferro e três ferros. Castelo 1: acertar o triângulo de madeira.
   Floating Planes por último (dois tiros: alto, depois baixo).
2. **South Promontory**: não começar por Highly Explosive; fazer antes os castelos que liberam as três bombas.
   Preferir ferro/três ferros a esperar explosões. A bomba de pavio não é usada em nenhum castelo.
   Junkyard Keeper: 4 tiros no normal; existe um truque de tiro bem baixo que nem sempre funciona.
3. **North Montes**: bomba de paraquedas (clicar no ar solta o paraquedas e ela cai rápido) e bomba remota.
   Não sair antes de os inimigos caírem.
4. **Terra Magnus**: fogo pega em madeira; elétrica conduz por metal; castelos de gelo: congelar e quebrar com ferro.
   Thick Walls por último na região.
5. **Kopis**: Solid City primeiro (libera o ácido); termina em Ballroom Dance.
