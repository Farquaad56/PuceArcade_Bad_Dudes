// Oracles YM2203 et YM3812 : pilote ymfm (BSD-3, ref/ymfm). Génère tests-data/ym2203/*.bin et tests-data/ym3812/*.bin.
// Conventions (identiques aux adaptateurs Rust, cartes T403 et T406) :
//  - YM2203 : horloge 1 500 000 Hz, fidélité OPN_FIDELITY_MED (celle de MAME) : 1 échantillon toutes les 12 horloges ;
//    sortie = 4 voies i16 LE par échantillon, dans l'ordre ymfm : [FM, SSG A, SSG B, SSG C].
//  - YM3812 : horloge 3 000 000 Hz : 1 échantillon toutes les 72 horloges ; sortie = 1 voie i16 LE.
//  - L'échantillon n (n>=1) est produit à ym_time = n*STEP. Avant lui : (1) écritures planifiées « avant l'échantillon n »
//    (ym_time = (n-1)*STEP), (2) timers dont l'échéance <= n*STEP, ordre chronologique (engine_timer_expired), (3) generate.
//  - set_timer(t,d) : échéance = ym_time au moment de l'appel + d (d<0 : arrêt). set_busy_end(c) : occupé jusqu'à ym_time+c.
//  - Fichiers *_status.bin : 1 octet par échantillon = read(0) après generate.
// Compilation : g++ -O1 -std=c++17 -Iref/ymfm/src tools/ymfm_golden.cpp ref/ymfm/src/ymfm_opn.cpp ref/ymfm/src/ymfm_opl.cpp
//               ref/ymfm/src/ymfm_ssg.cpp ref/ymfm/src/ymfm_adpcm.cpp ref/ymfm/src/ymfm_misc.cpp -o out/ymfm_golden
#include "ymfm_opn.h"
#include "ymfm_opl.h"
#include <algorithm>
#include <cstdio>
#include <string>
#include <vector>
using namespace ymfm;
struct Intf : ymfm_interface {
  uint64_t t = 0; int64_t dl[2] = {-1, -1}; uint64_t busy = 0; bool irq = false;
  void ymfm_set_timer(uint32_t n, int32_t d) override { dl[n] = d < 0 ? -1 : (int64_t)(t + d); }
  void ymfm_set_busy_end(uint32_t c) override { busy = t + c; }
  bool ymfm_is_busy() override { return t < busy; }
  void ymfm_update_irq(bool a) override { irq = a; }
  void fire(uint32_t n) { m_engine->engine_timer_expired(n); }
};
struct W { int before; int reg; int val; };
template <class Chip>
static void run(const char *dir, const std::string &name, std::vector<W> w, uint32_t step, bool status = false) {
  Intf in; Chip chip(in);
  if constexpr (std::is_same_v<Chip, ym2203>) chip.set_fidelity(OPN_FIDELITY_MED);
  chip.reset();
  std::vector<int16_t> out; std::vector<uint8_t> st; size_t wi = 0;
  for (int n = 1; n <= 1000; n++) {
    in.t = (uint64_t)(n - 1) * step;
    while (wi < w.size() && w[wi].before <= n) { chip.write(0, w[wi].reg); chip.write(1, w[wi].val); wi++; }
    uint64_t target = (uint64_t)n * step;
    for (;;) {
      int b = -1;
      for (int k = 0; k < 2; k++) if (in.dl[k] >= 0 && (uint64_t)in.dl[k] <= target && (b < 0 || in.dl[k] < in.dl[b])) b = k;
      if (b < 0) break;
      in.t = in.dl[b]; in.dl[b] = -1; in.fire(b);
    }
    in.t = target;
    typename Chip::output_data o; chip.generate(&o, 1);
    for (uint32_t c = 0; c < Chip::OUTPUTS; c++) out.push_back((int16_t)std::max(-32768, std::min(32767, o.data[c])));
    if (status) st.push_back(chip.read(0));
  }
  std::string p = std::string("out/") + dir + "/" + name;
  FILE *f = fopen((p + ".bin").c_str(), "wb"); fwrite(out.data(), 2, out.size(), f); fclose(f);
  if (status) { f = fopen((p + "_status.bin").c_str(), "wb"); fwrite(st.data(), 1, st.size(), f); fclose(f); }
  long nz = 0; for (auto v : out) nz += v != 0;
  printf("%s/%-10s voies=%u non-zero=%ld\n", dir, name.c_str(), Chip::OUTPUTS, nz);
}
static void r(std::vector<W> &w, int b, int reg, int v) { w.push_back({b, reg, v}); }
static void opn_fm(std::vector<W> &w, int b, int tl) { // canal 0, algorithme 7, 4 opérateurs
  r(w, b, 0xB0, 0x07);
  for (int op = 0; op < 4; op++) { int o = op * 4; r(w, b, 0x30 + o, 0x01); r(w, b, 0x40 + o, tl); r(w, b, 0x50 + o, 0x1F);
    r(w, b, 0x60 + o, 0x05); r(w, b, 0x70 + o, 0x02); r(w, b, 0x80 + o, 0x24); }
  r(w, b, 0xA4, 0x22); r(w, b, 0xA0, 0x69); r(w, b, 0x28, 0xF0);
}
static void opl_melodic(std::vector<W> &w, int b, int ch, int fnum, int block, int wave) {
  static const int slot[9][2] = {{0,3},{1,4},{2,5},{8,11},{9,12},{10,13},{16,19},{17,20},{18,21}};
  for (int k = 0; k < 2; k++) { int s = slot[ch][k];
    r(w, b, 0x20 + s, 0x21); r(w, b, 0x40 + s, k ? 0x00 : 0x18); r(w, b, 0x60 + s, 0xF4); r(w, b, 0x80 + s, 0x26); r(w, b, 0xE0 + s, wave); }
  r(w, b, 0xC0 + ch, 0x06); r(w, b, 0xA0 + ch, fnum & 0xFF); r(w, b, 0xB0 + ch, 0x20 | (block << 2) | (fnum >> 8));
}
int main() {
  const uint32_t S2203 = 12, S3812 = 72;
  run<ym2203>("ym2203", "silence", {}, S2203);
  { std::vector<W> w; opn_fm(w, 1, 0x10); run<ym2203>("ym2203", "fm", w, S2203); }
  { std::vector<W> w; r(w, 1, 0, 0x10); r(w, 1, 1, 0); r(w, 1, 7, 0x3E); r(w, 1, 8, 0x0F); run<ym2203>("ym2203", "ssg", w, S2203); }
  { std::vector<W> w; r(w, 1, 0, 0x40); r(w, 1, 6, 0x08); r(w, 1, 7, 0x37); r(w, 1, 8, 0x10); r(w, 1, 0x0B, 0x20); r(w, 1, 0x0C, 0); r(w, 1, 0x0D, 0x0E);
    run<ym2203>("ym2203", "ssg_env", w, S2203); }
  { std::vector<W> w; r(w, 1, 0x24, 0xFF); r(w, 1, 0x25, 0x00); r(w, 1, 0x26, 0xF8); r(w, 1, 0x27, 0x3F); r(w, 600, 0x27, 0x15);
    run<ym2203>("ym2203", "timers", w, S2203, true); }
  { std::vector<W> w; r(w, 1, 0x2F, 0); opn_fm(w, 2, 0x20); r(w, 3, 0, 0x20); r(w, 3, 1, 0); r(w, 3, 7, 0x3E); r(w, 3, 8, 0x0A); r(w, 500, 0x28, 0x00);
    run<ym2203>("ym2203", "mix", w, S2203); }
  run<ym3812>("ym3812", "silence", {}, S3812);
  { std::vector<W> w; opl_melodic(w, 1, 0, 0x244, 4, 0); run<ym3812>("ym3812", "fm", w, S3812); }
  { std::vector<W> w; r(w, 1, 0x01, 0x20); opl_melodic(w, 1, 4, 0x1C1, 5, 1); opl_melodic(w, 1, 8, 0x157, 3, 3); r(w, 600, 0xB4, 0x05);
    run<ym3812>("ym3812", "waves", w, S3812); }
  { std::vector<W> w; for (int s : {16, 17, 18, 19, 20, 21}) { r(w, 1, 0x20 + s, 0x01); r(w, 1, 0x40 + s, 0x00); r(w, 1, 0x60 + s, 0xF6);
      r(w, 1, 0x80 + s, 0x37); }
    r(w, 1, 0xA6, 0x57); r(w, 1, 0xB6, 0x09); r(w, 1, 0xA7, 0x57); r(w, 1, 0xB7, 0x09); r(w, 1, 0xA8, 0x57); r(w, 1, 0xB8, 0x09);
    r(w, 1, 0xBD, 0x3F); r(w, 300, 0xBD, 0x20); r(w, 400, 0xBD, 0x37); run<ym3812>("ym3812", "rhythm", w, S3812); }
  { std::vector<W> w; r(w, 1, 0x02, 0xF0); r(w, 1, 0x03, 0xC0); r(w, 1, 0x04, 0x03); r(w, 700, 0x04, 0x80); r(w, 701, 0x04, 0x01);
    run<ym3812>("ym3812", "timers", w, S3812, true); }
  { std::vector<W> w; r(w, 1, 0x08, 0x40); r(w, 1, 0xBD, 0xC0); opl_melodic(w, 1, 1, 0x2AE, 4, 0); r(w, 2, 0x23, 0xE1); r(w, 2, 0x20, 0xE1);
    run<ym3812>("ym3812", "vib_trem", w, S3812); }
}
