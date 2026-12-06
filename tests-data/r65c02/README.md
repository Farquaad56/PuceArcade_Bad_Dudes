# Vecteurs R65C02, tirés de SingleStepTests/65x02 rockwell65c02 v1 (MIT, Thomas Harte et al.). GELÉS.
25 cas par code, 256 codes (6400 lignes). Produits par tools/oracle/sst_r65c02.py. Une ligne :
`code | registres de départ | mémoire initiale adr:val | registres finaux | octets écrits adr:val | durée en cycles`
Registres : a x y s p pc (hexadécimal). Mémoire non listée = 0. Les lectures ne sont pas comparées.
Octets écrits : dernière valeur écrite à chaque adresse pendant l'instruction.
CB (WAI) et DB (STP) : présents dans le fichier mais EXCLUS des tests (spec 10 §WAI/STP).
