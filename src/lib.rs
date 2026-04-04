pub trait Functor {
    type Wrapped<T>;

    fn fmap<A, B>(input: &Self::Wrapped<A>, f: impl Fn(&A) -> B) -> Self::Wrapped<B>;
}

pub trait Applicative: Functor {
    fn pure<A>(a: A) -> Self::Wrapped<A>;
    fn apply<A, B>(
        lhs: &Self::Wrapped<impl Fn(&A) -> B>,
        rhs: &Self::Wrapped<A>,
    ) -> Self::Wrapped<B>;
}

pub trait Monad: Applicative {
    fn ret<A>(a: A) -> Self::Wrapped<A> {
        Self::pure(a)
    }

    fn bind<A, B>(lhs: &Self::Wrapped<A>, rhs: impl Fn(&A) -> Self::Wrapped<B>)
    -> Self::Wrapped<B>;
}

macro_rules! doM {
    ($type:ident, {$bind_name:ident ; $head:expr}, $($block_tail:tt),+) => {
        $type::bind(&$head, move |$bind_name| {
            let $bind_name = *$bind_name;
            doM!($type, $($block_tail),+)
        })
    };
    ($type:ident, {$head:expr}, $($block_tail:tt),+) => {
        $type::bind(&$head, move |_| {
            doM!($type, $($block_tail),+)
        })
    };
    ($type:ident, {$block_head:expr}) => {
        $block_head
    };
}


#[derive(Debug, PartialEq, Eq)]
enum Maybe<A> {
    Nothing,
    Just(A),
}

impl Functor for Maybe<()> {
    type Wrapped<T> = Maybe<T>;

    fn fmap<A, B>(input: &Self::Wrapped<A>, f: impl Fn(&A) -> B) -> Self::Wrapped<B> {
        match input {
            Maybe::Nothing => Maybe::Nothing,
            Maybe::Just(x) => Maybe::Just(f(x)),
        }
    }
}

impl Applicative for Maybe<()> {
    fn pure<A>(a: A) -> Self::Wrapped<A> {
        Maybe::Just(a)
    }

    fn apply<A, B>(
        lhs: &Self::Wrapped<impl Fn(&A) -> B>,
        rhs: &Self::Wrapped<A>,
    ) -> Self::Wrapped<B> {
        match lhs {
            Maybe::Nothing => Maybe::Nothing,
            Maybe::Just(f) => Maybe::fmap(rhs, f),
        }
    }
}

impl Monad for Maybe<()> {
    fn bind<A, B>(lhs: &Self::Wrapped<A>, f: impl Fn(&A) -> Self::Wrapped<B>) -> Self::Wrapped<B> {
        match lhs {
            Maybe::Nothing => Maybe::Nothing,
            Maybe::Just(x) => f(x),
        }
    }
}

fn main() {
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maybe_functor() {
        let val1 = Maybe::Just(3);
        let val2 = Maybe::Nothing;

        assert_eq!(Maybe::fmap(&val1, |x| x * 2), Maybe::Just(6));
        assert_eq!(Maybe::fmap(&val2, |x| x * 2), Maybe::Nothing);
    }

    #[test]
    fn maybe_applicative_pure() {
        assert_eq!(Maybe::pure(1), Maybe::Just(1));
    }

    #[test]
    fn maybe_applicative_apply_1() {
        let res = Maybe::apply(&Maybe::pure(|x: &i32| x + 1), &Maybe::Just(2));
        assert_eq!(res, Maybe::Just(3));
    }

    #[test]
    fn maybe_applicative_apply_2() {
        let res = Maybe::apply(
            &Maybe::apply(
                &Maybe::pure(|x: &i32| {
                    let x_val = *x;
                    move |y: &i32| x_val + *y
                }),
                &Maybe::Just(3),
            ),
            &Maybe::Just(5),
        );
        assert_eq!(res, Maybe::Just(8));
    }

    #[test]
    fn maybe_monad() {
        let safe_div = |x: &i32| {
            let x_val = *x;
            move |y: &i32| {
                let y_val = *y;
                if y_val == 0 {
                    Maybe::Nothing
                } else {
                    Maybe::Just(x_val / y_val)
                }
            }
        };

        let res = Maybe::bind(&Maybe::ret(3), safe_div(&9));
        assert_eq!(res, Maybe::Just(3));
        let res = Maybe::bind(&Maybe::ret(0), safe_div(&9));
        assert_eq!(res, Maybe::Nothing);
    }

    #[test]
    fn do_notation() {
        let res = doM! { Maybe,
            {x ; Maybe::Just(1)},
            {y ; Maybe::Just(2)},
            {Maybe::ret(x + y)}
        };

        assert_eq!(res, Maybe::Just(3));
    }

    #[test]
    fn do_notation_2() {
        let res = doM! { Maybe,
            {x ; Maybe::Just(1)},
            {y ; Maybe::<u32>::Nothing },
            {Maybe::ret(x + y)}
        };

        assert_eq!(res, Maybe::<u32>::Nothing);
    }

    #[test]
    fn do_notation_3() {
        let res = doM! { Maybe,
            {x ; Maybe::Just(1)},
            { Maybe::Just(10) },
            {y ; Maybe::Just(2) },
            {Maybe::ret(x + y)}
        };

        assert_eq!(res, Maybe::Just(3));
    }

    #[test]
    fn do_notation_4() {
        let res = doM! { Maybe,
            {x ; Maybe::Just(1)},
            { Maybe::<u32>::Nothing },
            {y ; Maybe::Just(2) },
            {Maybe::ret(x + y)}
        };

        assert_eq!(res, Maybe::Nothing);
    }
}
