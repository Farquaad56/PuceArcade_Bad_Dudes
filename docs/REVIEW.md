# Revue de fin de phase (session Claude, pas le codeur)
Dire à Claude : « revue de la phase Px du projet Bad Dudes ».
1. Relire les diffs de la phase (`git log --oneline`, `git diff <début>..<fin>`).
2. Vérifier : specs respectées, tests non affaiblis, fichiers gelés intacts, limites de taille, pas de `unwrap`.
3. Rejouer la gate. Comparer aux sources de `ref/` les points à risque :
   - P2 : mode décimal, durées (page franchie, branchements, BBR/BBS), B et U de P, interruptions ;
   - P3 : INT1 (niveau), ordre des actions sur P2, fronts des bits 2, 6, 7 ;
   - P4 : conventions de temps des puces (12 / 72 horloges), timers et IRQ ;
   - P5 : miroirs, COMBINE_DATA (UDS/LDS), DMA sprites, HOLD_LINE de l'IRQ 5 ;
   - P6 : formes BAC06, colonne majeure, couches L0/L1, ordre des sprites ;
   - P7 : ordre des événements, rendu au début de la ligne suivante, IRQ 6 et VBLANK.
4. Corriger par de nouvelles cartes (`Txxxb`), répondre à QUESTIONS.md.
