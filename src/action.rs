use crate::resource::ResourceDefinition;

macro_rules! actions {
    (@hide_when_maxed_resource) => {
        None
    };
    (@hide_when_maxed_resource $resource:ident) => {
        Some(ResourceDefinition::$resource)
    };
    ($($variant:ident {
        name: $name:literal,
        tooltip: $tooltip:literal
        $(, inputs: [$(($input_resource:ident, $input_amount:literal)),* $(,)?])?
        $(, outputs: [$(($output_resource:ident, $output_amount:literal)),* $(,)?])?
        $(, hide_when_maxed: $hide_when_maxed_resource:ident)?
        $(,)?
    }),+ $(,)?) => {
        #[derive(Clone, Copy, PartialEq, Eq, Hash)]
        pub enum ActionDefinition {
            $($variant),+
        }

        impl ActionDefinition {
            pub const ALL: &'static [Self] = &[$(Self::$variant),+];

            pub const fn name(self) -> &'static str {
                match self {
                    $(Self::$variant => $name),+
                }
            }
            pub const fn tooltip(self) -> &'static str {
                match self {
                    $(Self::$variant => $tooltip),+
                }
            }
            pub const fn inputs(self) -> &'static [(ResourceDefinition, u32)] {
                match self {
                    $(Self::$variant => &[$($((ResourceDefinition::$input_resource, $input_amount)),*)?]),+
                }
            }
            pub const fn outputs(self) -> &'static [(ResourceDefinition, u32)] {
                match self {
                    $(Self::$variant => &[$($((ResourceDefinition::$output_resource, $output_amount)),*)?]),+
                }
            }
            /// Hidden when this resource is maxed
            pub fn hide_when_maxed(self) ->  Option<ResourceDefinition> {
                match self{
                    $(Self::$variant => actions!(@hide_when_maxed_resource $($hide_when_maxed_resource)?)),+
                }
            }
        }

        $(const _: () = { // assert no empty tooltips
            let action = ActionDefinition::$variant;
            assert!(
                !action.tooltip().is_empty(),
                concat!(stringify!($variant), ": empty tooltip")
            );
        };)+
        $(const _: () = { // assert at least one input or output per action
            let action = ActionDefinition::$variant;
            assert!(
                !action.inputs().is_empty() || !action.outputs().is_empty(),
                concat!(stringify!($variant), ": no inputs or outputs")
            );
        };)+
    };
}

actions! {
    GatherHerbs { name: "Gather Herbs", tooltip: "Forage near town for the plants you've been taught were valuable.", outputs: [(Herbs, 1)], hide_when_maxed: HerbGarden },
    PlantHerbGarden { name: "Plant Herbs", tooltip: "No need to forage if you can grow them yourself", inputs: [(Herbs, 20), (Gold, 10)], outputs:[(HerbGarden, 1)], hide_when_maxed: HerbGarden },
    SellHerbs { name: "Sell Herbs", tooltip: "These ingredients are always in demand.", inputs: [(Herbs, 5)], outputs: [(Gold, 3)] },
    BuyPurse { name: "Buy Purse", tooltip: "A way to hold more money", inputs: [(Gold, 10)], outputs: [(Purse, 1)], hide_when_maxed: Purse },
    BuyAlchemySet { name: "Buy Alchemy Set", tooltip: "You already have the herbs, might as well learn how they're used.", inputs: [(Gold, 25)], outputs: [(AlchemySet, 1)], hide_when_maxed: AlchemySet },
    DrawWater { name: "Draw Some Water", tooltip: "The well in town is free to use", outputs: [(Water, 2)], hide_when_maxed: WaterElemental },
    BuyBucket { name: "Buy Bucket", tooltip: "Advanced water storage device", inputs: [(Gold, 20)], outputs: [(Bucket, 1)], hide_when_maxed: Bucket },
    SummonWaterElemental { name: "Summon Water Elemental", tooltip: "TODO", outputs: [(WaterElemental, 1)], hide_when_maxed: WaterElemental },
    CraftBasicPotion { name: "Craft Basic Potion", tooltip: "Isn't this just vegetable soup?", inputs: [(Water, 3), (Herbs, 5)], outputs: [(BasicPotion, 1)] },
    BuyPotionShelf { name: "Buy Potion Shelf", tooltip: "It has to be a shelf.", inputs: [(Gold, 30)], outputs: [(PotionShelf, 1)], hide_when_maxed: PotionShelf },
}
