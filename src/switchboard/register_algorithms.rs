

#[macro_export]
macro_rules! register_algorithms {
    ( $( $name:literal => $variant:ident ( $type:path ) ),* $(,)? ) => {
        pub enum AlgorithmBox {
            $( $variant($type), )*
        }

        impl AlgorithmBox {
            pub fn run_on<Dom>(
                &mut self,
                dom: Dom,
                base_config: &Configuration,
            ) -> Result<SearchResult, String>
            where
                Dom: Domain,
                $( $type: Algorithm<Dom, Dom::TStateReg>, )*
                $( <$type as Algorithm<Dom, Dom::TStateReg>>::PoolNode: Traceable + std::fmt::Debug, )*
            {
                match self {
                    $( Self::$variant(a) => run(a, dom, base_config), )*
                }
            }
        }

        pub static ALGORITHMS: &[AlgorithmEntry] = &[
            $(
                AlgorithmEntry {
                    name: $name,
                    schema: <$type as Parameterized>::schema,
                    make: |conf| AlgorithmBox::$variant(<$type as AlgorithmFactory>::new(conf)),
                },
            )*
        ];
    };
}
