//! Interface entre le CPU et la carte (GELÉE).

/// Espace d'adressage 64 Ko vu par le CPU. Chaque appel = un cycle de bus (les lectures factices comptent :
/// spec 10 §Accès factices).
pub trait Bus {
    fn read(&mut self, addr: u16) -> u8;
    fn write(&mut self, addr: u16, data: u8);
}
