mod region;

pub use region::Region;

pub trait Frame: Clone + PartialEq + Default + 'static {
    type Output;
    type Header: Region<Output = Self::Output>;
    type Body: Region<Output = Self::Output>;
    type Footer: Region<Output = Self::Output>;

    fn body(&self) -> Self::Body;

    fn maybe_header(&self) -> Option<Self::Header> {
        None
    }

    fn maybe_footer(&self) -> Option<Self::Footer> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    mod fixture {
        use super::*;

        #[derive(Clone, Debug, PartialEq, Eq, Default)]
        pub(super) struct Body;

        impl Region for Body {
            type Output = String;

            fn render(&self) -> Self::Output {
                String::from("body")
            }
        }

        #[derive(Clone, Debug, PartialEq, Eq, Default)]
        pub(super) struct BodyFrame;

        impl Frame for BodyFrame {
            type Output = String;
            type Header = Body;
            type Body = Body;
            type Footer = Body;

            fn body(&self) -> Self::Body {
                Body
            }
        }
    }

    #[test]
    fn a_frame_that_names_only_its_body_has_no_header_and_no_footer() {
        let frame = fixture::BodyFrame;

        let output = frame.body().render();

        assert_eq!(output, "body");
        assert_eq!(frame.maybe_header(), None);
        assert_eq!(frame.maybe_footer(), None);
    }
}
