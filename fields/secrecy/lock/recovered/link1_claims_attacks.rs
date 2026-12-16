
#[cfg(test)]
mod attacks {
    use super::*;
    fn b(seed: u8) -> [u8; 32] { [seed; 32] }

    /// F1: one relay on ONE road forges the shares of the other indices; the other roads' final
    /// hops are dropped. B joins a value the relay chose. The relay then confirms a first session
    /// with B in A's name (exchange forged). B is proven with the attacker.
    #[test]
    fn one_relay_plus_drops_chooses_bs_first_round_value() {
        let value = b(40);
        let shares = round_split(7, &value, &[b(41).to_vec(), b(42).to_vec()]).unwrap();
        // relay on road 0 sees shares[0] only; it forges index 1 and 2
        let mut f1 = shares[1].clone(); f1.bytes = vec![0xAA; 32];
        let mut f2 = shares[2].clone(); f2.bytes = vec![0x55; 32];
        let mut j = RoundJoin::new(7, 3).unwrap();
        j.add(&shares[0]).unwrap(); j.add(&f1).unwrap(); j.add(&f2).unwrap();
        let joined_b = j.take().unwrap();
        // attacker computes it from what it saw and chose
        let mut known = [0u8; 32];
        for i in 0..32 { known[i] = shares[0].bytes[i] ^ 0xAA ^ 0x55; }
        assert_eq!(joined_b, known);
        let mut bdev = Secret::from_round(joined_b);
        let mut fake_a = Secret::from_round(known);
        let t = round_transcript(7, 3, b"A", b"B", b"fresh-attacker", b"fresh-b");
        let (mut ab, pb) = bdev.open(Role::Responder, b"x-attacker-knows", &t).unwrap();
        let (mut af, pf) = fake_a.open(Role::Initiator, b"x-attacker-knows", &t).unwrap();
        assert_eq!(fake_a.accept(&mut af, &pb), Ok(None));
        assert_eq!(bdev.accept(&mut ab, &pf), Ok(None));
        let kb = bdev.finish(ab).unwrap(); let kf = fake_a.finish(af).unwrap();
        assert_eq!(kb, kf);
        assert!(bdev.proven());
    }

    /// F2: a state saved before open_round (round_sent = false), reloaded after the far end
    /// mixed, may void the round; the two ends are then parted for good.
    #[test]
    fn a_state_saved_one_step_late_with_a_round_parts_two_ends() {
        let mut a = Secret::trade(&b(1), &b(2));
        let mut bb = Secret::trade(&b(2), &b(1));
        a.hold_round(b(5)).unwrap(); bb.hold_round(b(5)).unwrap();
        let saved = a.save();
        let (aa, pa) = a.open_round(Role::Initiator, b"r").unwrap();
        let (mut ab, pb) = bb.open_round(Role::Responder, b"r").unwrap();
        let _ = pb; // lost
        assert_eq!(bb.accept(&mut ab, &pa), Ok(None));
        bb.finish(ab).unwrap(); // b mixed
        a.abandon(aa);
        let mut a = Secret::load(&saved).unwrap(); // crash, state from before open_round
        assert_eq!(a.void_round(), Ok(()));
        for n in 0..6u8 {
            let (mut x, px) = a.open(Role::Initiator, b"x", &[n]).unwrap();
            let (mut y, py) = bb.open(Role::Responder, b"x", &[n]).unwrap();
            assert!(a.accept(&mut x, &py).is_err());
            assert!(bb.accept(&mut y, &px).is_err());
            a.abandon(x); bb.abandon(y);
        }
    }

    /// F3: a holder of v (copied device) moves B more than SEARCH steps ahead; the real pair is
    /// then parted for good.
    #[test]
    fn a_copier_parts_the_real_pair_for_good() {
        let mut a = Secret::trade(&b(1), &b(2));
        let mut bb = Secret::trade(&b(2), &b(1));
        let mut copy = Secret::load(&a.save()).unwrap();
        for n in 0..(SEARCH as u8 + 1) {
            let (mut c, pc) = copy.open(Role::Initiator, b"x", &[n]).unwrap();
            let (mut y, py) = bb.open(Role::Responder, b"x", &[n]).unwrap();
            copy.accept(&mut c, &py).unwrap(); bb.accept(&mut y, &pc).unwrap();
            copy.finish(c).unwrap(); bb.finish(y).unwrap();
        }
        let (mut x, px) = a.open(Role::Initiator, b"x", b"z").unwrap();
        let (mut y, py) = bb.open(Role::Responder, b"x", b"z").unwrap();
        assert!(a.accept(&mut x, &py).is_err());
        assert!(bb.accept(&mut y, &px).is_err());
    }

    /// F4: abandon after an accept that moved: "Nothing moves" is false.
    #[test]
    fn abandon_after_a_move_has_moved() {
        let mut a = Secret::trade(&b(1), &b(2));
        let mut bb = Secret::trade(&b(2), &b(1));
        // put b one ahead
        let (mut x, px) = a.open(Role::Initiator, b"x", b"1").unwrap();
        let (mut y, py) = bb.open(Role::Responder, b"x", b"1").unwrap();
        let _ = py; bb.accept(&mut y, &px).unwrap(); bb.finish(y).unwrap(); a.abandon(x);
        let v0 = a.value;
        let (mut x, _) = a.open(Role::Initiator, b"x", b"2").unwrap();
        let (y, py) = bb.open(Role::Responder, b"x", b"2").unwrap();
        assert!(matches!(a.accept(&mut x, &py), Ok(Some(_))));
        a.abandon(x); bb.abandon(y);
        assert_ne!(a.value, v0);
    }

    /// F5: a leaked Attempt (dropped without finish/abandon) leaves the secret Busy for good.
    #[test]
    fn a_dropped_attempt_wedges_the_secret() {
        let mut a = Secret::trade(&b(1), &b(2));
        { let _ = a.open(Role::Initiator, b"x", b"t").unwrap(); }
        assert!(matches!(a.open(Role::Initiator, b"x", b"t2"), Err(Refusal::Busy)));
    }

    /// F6: an attempt from one secret finished on another moves the other with no proof under it.
    #[test]
    fn finish_takes_any_confirmed_attempt() {
        let mut a = Secret::trade(&b(1), &b(2));
        let mut bb = Secret::trade(&b(2), &b(1));
        let mut other = Secret::trade(&b(9), &b(8));
        let (mut x, _px) = a.open(Role::Initiator, b"x", b"t").unwrap();
        let (y, py) = bb.open(Role::Responder, b"x", b"t").unwrap();
        a.accept(&mut x, &py).unwrap();
        let v = other.value;
        assert!(other.finish(x).is_ok());
        assert_ne!(other.value, v);
        bb.abandon(y);
    }
}
