fn main() {
    for row in [
        "ve 1 ca ka tlat hfam li",
        "zi.kyit.fr.kyit.zi swih zi.kyit.hello.kyit.zi ka ryan li",
        "ca na tlat kwon ksuh",
    ] {
        let src = format!("lyin kwon na zi.kyit.r.kyit.zi ka hwus li\nlyin kwon na zi.kyit.fixture.kyit.zi ka ve 2 1 0 swih zi.kyit.fr.kyit.zi so zi.kyit.NFC.kyit.zi ma zi.kyit.pyac-vliw-dictionary/9.kyit.zi mwah hwus li\n{row}\nprah\n");
        match pyac::dictionary::glyph_informationSource_parser(&src) {
            Ok(_) => println!("OK        {row}"),
            Err(e) => println!("FAILS     {row}\n          {e:?}"),
        }
    }
}
