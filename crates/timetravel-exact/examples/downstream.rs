use timetravel_exact::{ExactError, ExactFraction, Num};

fn main() -> Result<(), ExactError> {
    // 400/3 quarter notes a minute at 48 kHz: frames per quarter = 60 * 48000 / (400/3).
    let tempo = ExactFraction::new(400, 3)?;
    let frames_per_minute = ExactFraction::from_integer(60 * 48_000)?;
    let per_quarter = frames_per_minute.checked_div(tempo)?;
    assert_eq!(
        (per_quarter.numerator(), per_quarter.denominator()),
        (21_600, 1)
    );
    println!("frames per quarter: {}", per_quarter.floor());
    // Exact, never float: 1/3 + 1/6 = 1/2.
    let half = ExactFraction::new(1, 3)?.checked_add(ExactFraction::new(1, 6)?)?;
    assert_eq!((half.numerator(), half.denominator()), (1, 2));
    println!("1/3 + 1/6 = {}/{}", half.numerator(), half.denominator());
    // A wide intermediate is fine; only a reduced result beyond 2^127 - 1 is refused.
    let wide = Num::from_integer(i128::MAX).times(&Num::from_integer(4))?;
    assert!(wide.to_fraction().is_err()); // 2^129 - 4: beyond the bound as an output
    let back = wide.divided_by(&Num::from_integer(8))?; // i128::MAX / 2: fits
    assert!(back.to_fraction().is_ok());
    println!("wide intermediate refused as an output, reduced result kept: true");
    Ok(())
}
