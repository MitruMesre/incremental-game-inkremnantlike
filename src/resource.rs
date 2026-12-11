macro_rules! resources {
    (@root) => {
        None
    };
    (@root $root:ident) => {
        Some(Self::$root)
    };
    (@hidden) => {
        false
    };
    (@hidden $hidden:ident) => {
        $hidden
    };
    ($($variant:ident {
        name: $name:literal,
        default_max: $default_max:literal
        $(, root: $root:ident)?
        $(, max_capacity_grants: [$(($capacity_target:ident, $capacity_amount:literal)),* $(,)?])?
        $(, per_second_grants: [$(($rate_target:ident, $rate_amount:literal)),* $(,)?])?
        $(, hidden: $hidden:ident)?
        $(,)?
    }),+ $(,)?) => {
        #[derive(Clone, Copy, PartialEq, Eq, Hash)]
        pub enum ResourceDefinition {
            $($variant),+
        }

        impl ResourceDefinition {
            pub const _ALL: &'static [Self] = &[$(Self::$variant),+];

            pub const fn name(self) -> &'static str {
                match self {
                    $(Self::$variant => $name),+
                }
            }
            pub const fn default_max(self) -> u32 {
                match self {
                    $(Self::$variant => $default_max),+
                }
            }
            pub const fn root(self) -> Option<Self> {
                match self {
                    $(Self::$variant => resources!(@root $($root)?)),+
                }
            }
            pub const fn max_capacity_grants(self) -> &'static [(Self, u32)] {
                match self {
                    $(Self::$variant => &[$($((Self::$capacity_target, $capacity_amount)),*)?]),+
                }
            }
            pub const fn per_second_grants(self) -> &'static [(Self, u32)] {
                match self {
                    $(Self::$variant => &[$($((Self::$rate_target, $rate_amount)),*)?]),+
                }
            }
            pub const fn hidden(self) -> bool {
                match self {
                    $(Self::$variant => resources!(@hidden $($hidden)?)),+
                }
            }
        }

        $(const _: () = { // assert roots may nest only once
            if let Some(root) = ResourceDefinition::$variant.root() {
                assert!(
                    root.root().is_none(),
                    concat!(stringify!($variant), ": resource roots may nest only once")
                );
            }
        };)+
    };
}

resources! {
    Herbs { name: "Herbs", default_max: 20 },
    Gold { name: "Gold", default_max: 10 },
    Purse { name: "Purse", default_max: 3, root: Gold, max_capacity_grants: [(Gold, 30)] },
    AlchemySet { name: "Alchemy Set", default_max: 1, hidden: true }, // progression/gating item; hidden.
    HerbGarden { name: "Herb Garden", default_max: 4, root: Herbs, max_capacity_grants: [(Herbs, 20)], per_second_grants: [(Herbs, 1)] },
    BasicPotion { name: "Potion", default_max: 5 },
    Water { name: "Water", default_max: 0 },
    Bucket { name: "Bucket", default_max: 3, root: Water, max_capacity_grants: [(Water, 10)] },
    PotionShelf { name: "Potion Shelf", default_max: 3, root: BasicPotion, max_capacity_grants: [(BasicPotion, 5)] },
    WaterElemental { name: "Water Elemental", default_max: 1, root: Water, per_second_grants: [(Water, 1)] },
}
