//! As contas dos eixos: marcas redondas, datas e o que cabe na largura.

/// Uma data do calendário, sem fuso: o que o app passa é o que aparece.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ChartDate {
    pub year: i32,
    /// 1 a 12.
    pub month: u32,
    /// 1 a 31.
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
}

const DAY: i64 = 86_400;

impl ChartDate {
    /// O dia, à meia-noite.
    pub fn new(year: i32, month: u32, day: u32) -> Self {
        Self {
            year,
            month,
            day,
            hour: 0,
            minute: 0,
            second: 0,
        }
    }

    pub fn at(mut self, hour: u32, minute: u32, second: u32) -> Self {
        (self.hour, self.minute, self.second) = (hour, minute, second);
        self
    }

    /// Segundos desde 01/01/1970, o `x` de um [`crate::ChartPoint`].
    pub fn timestamp(self) -> f64 {
        // `days_from_civil`, de Howard Hinnant.
        let year = i64::from(self.year) - i64::from(self.month <= 2);
        let era = year.div_euclid(400);
        let of_era = year.rem_euclid(400);
        let month = (i64::from(self.month) + 9) % 12;
        let of_year = (153 * month + 2) / 5 + i64::from(self.day) - 1;
        let days = era * 146_097 + of_era * 365 + of_era / 4 - of_era / 100 + of_year - 719_468;
        let time =
            i64::from(self.hour) * 3600 + i64::from(self.minute) * 60 + i64::from(self.second);
        (days * DAY + time) as f64
    }

    pub fn from_timestamp(seconds: f64) -> Self {
        // Uns 200 mil anos para cada lado: longe de estourar o ano.
        let seconds = seconds.clamp(-6e12, 6e12).floor() as i64;
        let (days, time) = (seconds.div_euclid(DAY), seconds.rem_euclid(DAY));
        // `civil_from_days`, de Howard Hinnant.
        let days = days + 719_468;
        let era = days.div_euclid(146_097);
        let of_era = days.rem_euclid(146_097);
        let year = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
        let of_year = of_era - (365 * year + year / 4 - year / 100);
        let month = (5 * of_year + 2) / 153;
        let day = of_year - (153 * month + 2) / 5 + 1;
        let month = if month < 10 { month + 3 } else { month - 9 };
        Self {
            year: (year + era * 400 + i64::from(month <= 2)) as i32,
            month: month as u32,
            day: day as u32,
            hour: (time / 3600) as u32,
            minute: (time / 60 % 60) as u32,
            second: (time % 60) as u32,
        }
    }
}

impl From<ChartDate> for f64 {
    fn from(date: ChartDate) -> f64 {
        date.timestamp()
    }
}

/// De quanto em quanto são as marcas do eixo de datas.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DateUnit {
    Second,
    Minute,
    Hour,
    Day,
    Month,
    Year,
}

impl DateUnit {
    /// Duração aproximada, em segundos.
    fn seconds(self) -> f64 {
        match self {
            Self::Second => 1.,
            Self::Minute => 60.,
            Self::Hour => 3600.,
            Self::Day => DAY as f64,
            Self::Month => 30. * DAY as f64,
            Self::Year => 365. * DAY as f64,
        }
    }
}

/// Os passos do eixo de datas, do mais fino ao mais largo.
pub(super) fn date_steps() -> impl Iterator<Item = (DateUnit, i64)> {
    use DateUnit::*;
    [
        (Second, 1),
        (Second, 5),
        (Second, 15),
        (Second, 30),
        (Minute, 1),
        (Minute, 5),
        (Minute, 15),
        (Minute, 30),
        (Hour, 1),
        (Hour, 3),
        (Hour, 6),
        (Hour, 12),
        (Day, 1),
        (Day, 2),
        (Day, 7),
        (Month, 1),
        (Month, 2),
        (Month, 3),
        (Month, 6),
    ]
    .into_iter()
    .chain(
        (0..5)
            .flat_map(|power| [1, 2, 5].map(|n| n * 10i64.pow(power)))
            .map(|n| (Year, n)),
    )
}

/// As datas redondas entre `min` e `max`; `None` se passam de `limit`.
pub(super) fn date_ticks(
    (min, max): (f64, f64),
    (unit, step): (DateUnit, i64),
    limit: usize,
) -> Option<Vec<f64>> {
    if (max - min) / (unit.seconds() * step as f64) > limit as f64 + 1. {
        return None;
    }
    let from = ChartDate::from_timestamp(min);
    let month_start = |months: i64| {
        let year = months.div_euclid(12) as i32;
        ChartDate::new(year, months.rem_euclid(12) as u32 + 1, 1).timestamp()
    };
    let at: Box<dyn Fn(i64) -> f64> = match unit {
        DateUnit::Year | DateUnit::Month => {
            let step = if unit == DateUnit::Year {
                step * 12
            } else {
                step
            };
            let first = (i64::from(from.year) * 12 + i64::from(from.month) - 1).div_euclid(step);
            Box::new(move |ix| month_start((first + ix) * step))
        }
        _ => {
            let size = unit.seconds() * step as f64;
            // As semanas começam na segunda: 05/01/1970 foi uma.
            let offset = if step == 7 { 4. * DAY as f64 } else { 0. };
            let first = ((min - offset) / size).floor();
            Box::new(move |ix| (first + ix as f64) * size + offset)
        }
    };
    Some(
        (0..)
            .map(at)
            .skip_while(|x| *x < min)
            .take_while(|x| *x <= max)
            .collect(),
    )
}

/// O menor passo redondo (1, 2 ou 5 vezes uma potência de dez) que não fica
/// abaixo de `rough`.
fn nice_step(rough: f64) -> f64 {
    let power = 10f64.powf(rough.log10().floor());
    let step = [1., 2., 5.]
        .into_iter()
        .map(|n| n * power)
        .find(|step| *step >= rough * (1. - 1e-9))
        .unwrap_or(10. * power);
    if step.is_finite() && step > 0. {
        step
    } else {
        1.
    }
}

/// As marcas redondas entre `min` e `max`, no máximo `intervals` espaços.
pub(super) fn round_ticks((min, max): (f64, f64), intervals: usize, whole: bool) -> Vec<f64> {
    let mut step = nice_step((max - min) / intervals.max(1) as f64);
    if whole {
        step = step.max(1.);
    }
    ticks_by(step, min, max)
}

fn ticks_by(step: f64, min: f64, max: f64) -> Vec<f64> {
    let first = (min / step - 1e-9).ceil();
    let count = ((max / step + 1e-9).floor() - first).clamp(-1., 100.) as i64;
    (0..=count)
        .map(|ix| {
            let tick = (first + ix as f64) * step;
            // Sem o `-0` nem o resto da multiplicação (0,30000000000000004).
            if tick.abs() < step * 1e-6 {
                0.
            } else {
                clean(tick)
            }
        })
        .collect()
}

/// Um valor que se pode desenhar: um número, e longe de estourar nas somas.
pub(super) fn usable(value: f64) -> bool {
    value.abs() < 1e150
}

/// O número sem o erro da última casa do `f64`, nem o `-0`.
pub(super) fn clean(value: f64) -> f64 {
    if value.fract() == 0. {
        return value + 0.;
    }
    format!("{value:.14e}").parse().unwrap_or(value)
}

/// O eixo dos valores.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct ValueAxis {
    pub min: f64,
    pub max: f64,
    pub ticks: Vec<f64>,
}

/// O que o eixo dos valores precisa mostrar.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct ValueRange {
    /// O menor e o maior valor; `None` sem dado nenhum.
    pub data: Option<(f64, f64)>,
    /// O que o app fixou.
    pub fixed: (Option<f64>, Option<f64>),
    /// O zero entra no eixo (barras).
    pub zero: bool,
    /// Só há números inteiros: nenhuma marca quebrada.
    pub whole: bool,
}

impl ValueRange {
    pub fn axis(self, length: f32) -> ValueAxis {
        let (mut min, mut max) = self.data.unwrap_or((0., 1.));
        if self.zero {
            (min, max) = (min.min(0.), max.max(0.));
        }
        let fixed = (
            self.fixed.0.filter(|v| usable(*v)),
            self.fixed.1.filter(|v| usable(*v)),
        );
        // Os dados todos fora do que o app fixou não viram o eixo do avesso.
        min = fixed.0.unwrap_or(min);
        max = fixed.1.unwrap_or(max);
        if max - min <= min.abs().max(max.abs()) * 1e-12 {
            // Todos iguais (ou invertidos): a linha fica no meio.
            let base = fixed.0.or(fixed.1).unwrap_or(min);
            let room = (base.abs() * 0.02).max(if self.whole || base == 0. { 1. } else { 0. });
            match fixed {
                (Some(_), _) => max = min + room,
                (None, Some(_)) => min = max - room,
                (None, None) if self.zero => max = min + room,
                (None, None) => (min, max) = (min - room, max + room),
            }
        }
        let intervals = (length / 32.).floor().clamp(1., 8.) as usize;
        let mut step = nice_step((max - min) / intervals as f64);
        // Num trecho fixado menor que 1, só as marcas quebradas aparecem.
        if self.whole && max - min >= 1. {
            step = step.max(1.);
        }
        if fixed.0.is_none() {
            min = (min / step + 1e-9).floor() * step;
        }
        if fixed.1.is_none() {
            max = (max / step - 1e-9).ceil() * step;
        }
        ValueAxis {
            min,
            max,
            ticks: ticks_by(step, min, max),
        }
    }
}

impl ValueAxis {
    /// 0 no começo do eixo, 1 no fim.
    pub fn at(&self, value: f64) -> f32 {
        ((value - self.min) / (self.max - self.min)) as f32
    }
}

/// Onde começa cada texto centrado em `center`, sem sair de `0..=room`;
/// `None` se dois ficam a menos de `gap`.
pub(super) fn fit(labels: &[(f32, f32)], room: f32, gap: f32) -> Option<Vec<f32>> {
    let mut end = f32::NEG_INFINITY;
    labels
        .iter()
        .map(|(center, width)| {
            let start = (center - width / 2.).min(room - width).max(0.);
            let free = start >= end + gap;
            end = start + width;
            free.then_some(start)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn range(min: f64, max: f64) -> ValueRange {
        ValueRange {
            data: Some((min, max)),
            fixed: (None, None),
            zero: false,
            whole: true,
        }
    }

    #[test]
    fn dates_go_and_come_back() {
        for (date, seconds) in [
            (ChartDate::new(1970, 1, 1), 0.),
            (ChartDate::new(2000, 2, 29), 951_782_400.),
            (ChartDate::new(2026, 12, 30).at(13, 5, 9), 1_798_635_909.),
            (ChartDate::new(1969, 12, 31).at(23, 59, 59), -1.),
        ] {
            assert_eq!(date.timestamp(), seconds, "{date:?}");
            assert_eq!(ChartDate::from_timestamp(seconds), date);
        }
        for day in (-800_000..800_000).step_by(97) {
            let seconds = (day * DAY) as f64;
            assert_eq!(
                ChartDate::from_timestamp(seconds).timestamp(),
                seconds,
                "dia {day}"
            );
        }
    }

    #[test]
    fn value_marks_are_round_and_hold_the_data() {
        let axis = range(2412., 2538.).axis(200.);
        assert_eq!(axis.ticks, [2400., 2450., 2500., 2550.]);
        assert_eq!((axis.min, axis.max), (2400., 2550.));
        for (min, max) in [(0.13, 0.98), (-7., 12.), (1., 1e9), (3e-7, 8e-7)] {
            let axis = ValueRange {
                whole: false,
                ..range(min, max)
            }
            .axis(240.);
            assert!(axis.min <= min && axis.max >= max, "{axis:?}");
            assert!((2..=9).contains(&axis.ticks.len()), "{axis:?}");
        }
    }

    #[test]
    fn equal_values_and_fixed_ends_keep_an_axis() {
        let axis = range(2400., 2400.).axis(200.);
        assert!(axis.min < 2400. && axis.max > 2400., "{axis:?}");
        let axis = ValueRange {
            zero: true,
            ..range(0., 0.)
        }
        .axis(200.);
        assert_eq!((axis.min, axis.max), (0., 1.));
        let fixed = |min, max| {
            ValueRange {
                fixed: (min, max),
                ..range(2412., 2538.)
            }
            .axis(200.)
        };
        let axis = fixed(Some(2300.), Some(2700.));
        assert_eq!((axis.min, axis.max), (2300., 2700.));
        // Os dados abaixo do mínimo fixado.
        let axis = fixed(Some(3000.), None);
        assert!(axis.min == 3000. && axis.max > 3000., "{axis:?}");
        // Um trecho estreito e longe do zero, e um menor que 1.
        let axis = fixed(Some(1e9), Some(1e9 + 0.5));
        assert_eq!((axis.min, axis.max), (1e9, 1e9 + 0.5));
        assert!(fixed(Some(0.2), Some(0.8)).ticks.len() > 2);
        // Contagens pequenas não ganham marcas quebradas.
        let axis = ValueRange {
            zero: true,
            ..range(1., 2.)
        }
        .axis(400.);
        assert_eq!(axis.ticks, [0., 1., 2.]);
    }

    #[test]
    fn date_marks_fall_on_the_calendar() {
        let at = |y, m, d| ChartDate::new(y, m, d).timestamp();
        let span = (at(2023, 2, 10), at(2024, 3, 2));
        let names = |step| {
            date_ticks(span, step, 40)
                .unwrap()
                .into_iter()
                .map(|x| {
                    let date = ChartDate::from_timestamp(x);
                    (date.year, date.month, date.day)
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(names((DateUnit::Year, 1)), [(2024, 1, 1)]);
        assert_eq!(
            names((DateUnit::Month, 3)),
            [(2023, 4, 1), (2023, 7, 1), (2023, 10, 1), (2024, 1, 1)]
        );
        assert!(date_ticks(span, (DateUnit::Day, 1), 40).is_none());
        // Segunda-feira.
        assert_eq!(
            date_ticks((at(2026, 12, 29), at(2027, 1, 5)), (DateUnit::Day, 7), 40),
            Some(vec![at(2027, 1, 4)])
        );
    }

    #[test]
    fn numbers_lose_only_the_rounding_error() {
        assert_eq!(clean(0.1 + 0.2), 0.3);
        assert_eq!(clean(12_345_678_901_234.), 12_345_678_901_234.);
        assert_eq!(clean(-0.).to_string(), "0");
    }

    #[test]
    fn labels_never_touch_nor_leave() {
        assert_eq!(
            fit(&[(0., 40.), (100., 40.)], 100., 12.),
            Some(vec![0., 60.])
        );
        assert_eq!(fit(&[(0., 40.), (50., 40.)], 100., 12.), None);
    }
}
