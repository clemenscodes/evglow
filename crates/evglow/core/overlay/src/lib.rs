pub mod decimal;
pub mod layout;
pub mod magnitude;
pub mod position;
pub mod size;

use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use layout::Layout;
use position::Position;
use size::Size;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct Overlay {
    layout: Layout,
    position: Position,
    size: Size,
}

impl Layer for Overlay {
    type Layer = DomainLayer;
}

impl ValueObject for Overlay {}

impl Overlay {
    pub fn layout(&self) -> Layout {
        self.layout
    }

    pub fn position(&self) -> Position {
        self.position
    }

    pub fn size(&self) -> Size {
        self.size
    }
}

impl From<(Layout, Position, Size)> for Overlay {
    fn from((layout, position, size): (Layout, Position, Size)) -> Self {
        Self {
            layout,
            position,
            size,
        }
    }
}

#[cfg(any(test, feature = "fixture"))]
pub mod tests {
    #[cfg(test)]
    use super::*;

    pub mod fixture {
        use crate::Overlay;
        use crate::decimal::Decimal;
        use crate::layout::Layout;
        use crate::magnitude::Magnitude;
        use crate::position::Position;
        use crate::size::Size;

        pub fn magnitude_factory(value: f64) -> Magnitude {
            let decimal = Decimal::try_from(value).unwrap();
            Magnitude::try_from(decimal).unwrap()
        }

        pub fn overlay_factory(size: Size) -> Overlay {
            let y_axis = Decimal::try_from(1860.0).unwrap();
            let position = Position::from((Decimal::default(), y_axis));
            Overlay::from((Layout::Qwertz, position, size))
        }
    }

    #[test]
    fn an_overlay_yields_its_layout_its_position_and_its_size() {
        let magnitude = fixture::magnitude_factory(300.0);
        let size = Size::Height { magnitude };

        let overlay = fixture::overlay_factory(size);

        let position = overlay.position();
        assert_eq!(overlay.layout(), Layout::Qwertz);
        assert_eq!(position.x_axis().value(), 0.0);
        assert_eq!(position.y_axis().value(), 1860.0);
        assert_eq!(overlay.size(), size);
    }
}
