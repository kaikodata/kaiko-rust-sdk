// @generated
impl serde::Serialize for Assets {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.base.is_empty() {
            len += 1;
        }
        if !self.quote.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.Assets", len)?;
        if !self.base.is_empty() {
            struct_ser.serialize_field("base", &self.base)?;
        }
        if !self.quote.is_empty() {
            struct_ser.serialize_field("quote", &self.quote)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for Assets {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "base",
            "quote",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Base,
            Quote,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "base" => Ok(GeneratedField::Base),
                            "quote" => Ok(GeneratedField::Quote),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = Assets;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.Assets")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<Assets, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut base__ = None;
                let mut quote__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Base => {
                            if base__.is_some() {
                                return Err(serde::de::Error::duplicate_field("base"));
                            }
                            base__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Quote => {
                            if quote__.is_some() {
                                return Err(serde::de::Error::duplicate_field("quote"));
                            }
                            quote__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(Assets {
                    base: base__.unwrap_or_default(),
                    quote: quote__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.Assets", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CantonOracleFeedV2 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.feed_category.is_empty() {
            len += 1;
        }
        if !self.feed_id.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.CantonOracleFeedV2", len)?;
        if !self.feed_category.is_empty() {
            struct_ser.serialize_field("feedCategory", &self.feed_category)?;
        }
        if !self.feed_id.is_empty() {
            struct_ser.serialize_field("feedId", &self.feed_id)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CantonOracleFeedV2 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "feed_category",
            "feedCategory",
            "feed_id",
            "feedId",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            FeedCategory,
            FeedId,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "feedCategory" | "feed_category" => Ok(GeneratedField::FeedCategory),
                            "feedId" | "feed_id" => Ok(GeneratedField::FeedId),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CantonOracleFeedV2;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.CantonOracleFeedV2")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CantonOracleFeedV2, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut feed_category__ = None;
                let mut feed_id__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::FeedCategory => {
                            if feed_category__.is_some() {
                                return Err(serde::de::Error::duplicate_field("feedCategory"));
                            }
                            feed_category__ = Some(map_.next_value()?);
                        }
                        GeneratedField::FeedId => {
                            if feed_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("feedId"));
                            }
                            feed_id__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(CantonOracleFeedV2 {
                    feed_category: feed_category__.unwrap_or_default(),
                    feed_id: feed_id__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.CantonOracleFeedV2", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ComputeIndexBaseAsset {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.asset.is_empty() {
            len += 1;
        }
        if self.weight != 0. {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.ComputeIndexBaseAsset", len)?;
        if !self.asset.is_empty() {
            struct_ser.serialize_field("asset", &self.asset)?;
        }
        if self.weight != 0. {
            struct_ser.serialize_field("weight", &self.weight)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ComputeIndexBaseAsset {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "asset",
            "weight",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Asset,
            Weight,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "asset" => Ok(GeneratedField::Asset),
                            "weight" => Ok(GeneratedField::Weight),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ComputeIndexBaseAsset;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.ComputeIndexBaseAsset")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ComputeIndexBaseAsset, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut asset__ = None;
                let mut weight__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Asset => {
                            if asset__.is_some() {
                                return Err(serde::de::Error::duplicate_field("asset"));
                            }
                            asset__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Weight => {
                            if weight__.is_some() {
                                return Err(serde::de::Error::duplicate_field("weight"));
                            }
                            weight__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                    }
                }
                Ok(ComputeIndexBaseAsset {
                    asset: asset__.unwrap_or_default(),
                    weight: weight__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.ComputeIndexBaseAsset", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ComputeIndexBucket {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.partition != 0 {
            len += 1;
        }
        if self.price != 0. {
            len += 1;
        }
        if self.volume != 0. {
            len += 1;
        }
        if self.count != 0 {
            len += 1;
        }
        if self.underlying_trade.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.ComputeIndexBucket", len)?;
        if self.partition != 0 {
            struct_ser.serialize_field("partition", &self.partition)?;
        }
        if self.price != 0. {
            struct_ser.serialize_field("price", &self.price)?;
        }
        if self.volume != 0. {
            struct_ser.serialize_field("volume", &self.volume)?;
        }
        if self.count != 0 {
            struct_ser.serialize_field("count", &self.count)?;
        }
        if let Some(v) = self.underlying_trade.as_ref() {
            struct_ser.serialize_field("underlyingTrade", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ComputeIndexBucket {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "partition",
            "price",
            "volume",
            "count",
            "underlying_trade",
            "underlyingTrade",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Partition,
            Price,
            Volume,
            Count,
            UnderlyingTrade,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "partition" => Ok(GeneratedField::Partition),
                            "price" => Ok(GeneratedField::Price),
                            "volume" => Ok(GeneratedField::Volume),
                            "count" => Ok(GeneratedField::Count),
                            "underlyingTrade" | "underlying_trade" => Ok(GeneratedField::UnderlyingTrade),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ComputeIndexBucket;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.ComputeIndexBucket")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ComputeIndexBucket, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut partition__ = None;
                let mut price__ = None;
                let mut volume__ = None;
                let mut count__ = None;
                let mut underlying_trade__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Partition => {
                            if partition__.is_some() {
                                return Err(serde::de::Error::duplicate_field("partition"));
                            }
                            partition__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Price => {
                            if price__.is_some() {
                                return Err(serde::de::Error::duplicate_field("price"));
                            }
                            price__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Volume => {
                            if volume__.is_some() {
                                return Err(serde::de::Error::duplicate_field("volume"));
                            }
                            volume__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Count => {
                            if count__.is_some() {
                                return Err(serde::de::Error::duplicate_field("count"));
                            }
                            count__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::UnderlyingTrade => {
                            if underlying_trade__.is_some() {
                                return Err(serde::de::Error::duplicate_field("underlyingTrade"));
                            }
                            underlying_trade__ = map_.next_value()?;
                        }
                    }
                }
                Ok(ComputeIndexBucket {
                    partition: partition__.unwrap_or_default(),
                    price: price__.unwrap_or_default(),
                    volume: volume__.unwrap_or_default(),
                    count: count__.unwrap_or_default(),
                    underlying_trade: underlying_trade__,
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.ComputeIndexBucket", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ComputeIndexFallbackInfo {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.fallback_used {
            len += 1;
        }
        if self.fallback_timestamp.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.ComputeIndexFallbackInfo", len)?;
        if self.fallback_used {
            struct_ser.serialize_field("fallbackUsed", &self.fallback_used)?;
        }
        if let Some(v) = self.fallback_timestamp.as_ref() {
            struct_ser.serialize_field("fallbackTimestamp", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ComputeIndexFallbackInfo {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "fallback_used",
            "fallbackUsed",
            "fallback_timestamp",
            "fallbackTimestamp",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            FallbackUsed,
            FallbackTimestamp,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "fallbackUsed" | "fallback_used" => Ok(GeneratedField::FallbackUsed),
                            "fallbackTimestamp" | "fallback_timestamp" => Ok(GeneratedField::FallbackTimestamp),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ComputeIndexFallbackInfo;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.ComputeIndexFallbackInfo")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ComputeIndexFallbackInfo, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut fallback_used__ = None;
                let mut fallback_timestamp__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::FallbackUsed => {
                            if fallback_used__.is_some() {
                                return Err(serde::de::Error::duplicate_field("fallbackUsed"));
                            }
                            fallback_used__ = Some(map_.next_value()?);
                        }
                        GeneratedField::FallbackTimestamp => {
                            if fallback_timestamp__.is_some() {
                                return Err(serde::de::Error::duplicate_field("fallbackTimestamp"));
                            }
                            fallback_timestamp__ = map_.next_value()?;
                        }
                    }
                }
                Ok(ComputeIndexFallbackInfo {
                    fallback_used: fallback_used__.unwrap_or_default(),
                    fallback_timestamp: fallback_timestamp__,
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.ComputeIndexFallbackInfo", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ComputeIndexUnderlyingTrade {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.exchange.is_empty() {
            len += 1;
        }
        if self.volume != 0. {
            len += 1;
        }
        if !self.id.is_empty() {
            len += 1;
        }
        if self.datetime.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.ComputeIndexUnderlyingTrade", len)?;
        if !self.exchange.is_empty() {
            struct_ser.serialize_field("exchange", &self.exchange)?;
        }
        if self.volume != 0. {
            struct_ser.serialize_field("volume", &self.volume)?;
        }
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if let Some(v) = self.datetime.as_ref() {
            struct_ser.serialize_field("datetime", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ComputeIndexUnderlyingTrade {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "exchange",
            "volume",
            "id",
            "datetime",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Exchange,
            Volume,
            Id,
            Datetime,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "exchange" => Ok(GeneratedField::Exchange),
                            "volume" => Ok(GeneratedField::Volume),
                            "id" => Ok(GeneratedField::Id),
                            "datetime" => Ok(GeneratedField::Datetime),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ComputeIndexUnderlyingTrade;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.ComputeIndexUnderlyingTrade")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ComputeIndexUnderlyingTrade, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut exchange__ = None;
                let mut volume__ = None;
                let mut id__ = None;
                let mut datetime__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Exchange => {
                            if exchange__.is_some() {
                                return Err(serde::de::Error::duplicate_field("exchange"));
                            }
                            exchange__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Volume => {
                            if volume__.is_some() {
                                return Err(serde::de::Error::duplicate_field("volume"));
                            }
                            volume__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Datetime => {
                            if datetime__.is_some() {
                                return Err(serde::de::Error::duplicate_field("datetime"));
                            }
                            datetime__ = map_.next_value()?;
                        }
                    }
                }
                Ok(ComputeIndexUnderlyingTrade {
                    exchange: exchange__.unwrap_or_default(),
                    volume: volume__.unwrap_or_default(),
                    id: id__.unwrap_or_default(),
                    datetime: datetime__,
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.ComputeIndexUnderlyingTrade", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ConstantDurationFuture {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.computed_cdf != 0. {
            len += 1;
        }
        if !self.exchange.is_empty() {
            len += 1;
        }
        if self.front_future.is_some() {
            len += 1;
        }
        if self.back_future.is_some() {
            len += 1;
        }
        if self.constant_duration != 0. {
            len += 1;
        }
        if self.status != 0 {
            len += 1;
        }
        if self.rate_quote_conversion.is_some() {
            len += 1;
        }
        if self.forecast.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.ConstantDurationFuture", len)?;
        if self.computed_cdf != 0. {
            struct_ser.serialize_field("computedCdf", &self.computed_cdf)?;
        }
        if !self.exchange.is_empty() {
            struct_ser.serialize_field("exchange", &self.exchange)?;
        }
        if let Some(v) = self.front_future.as_ref() {
            struct_ser.serialize_field("frontFuture", v)?;
        }
        if let Some(v) = self.back_future.as_ref() {
            struct_ser.serialize_field("backFuture", v)?;
        }
        if self.constant_duration != 0. {
            struct_ser.serialize_field("constantDuration", &self.constant_duration)?;
        }
        if self.status != 0 {
            let v = ConstantDurationFutureStatus::try_from(self.status)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.status)))?;
            struct_ser.serialize_field("status", &v)?;
        }
        if let Some(v) = self.rate_quote_conversion.as_ref() {
            struct_ser.serialize_field("rateQuoteConversion", v)?;
        }
        if let Some(v) = self.forecast.as_ref() {
            struct_ser.serialize_field("forecast", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ConstantDurationFuture {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "computed_cdf",
            "computedCdf",
            "exchange",
            "front_future",
            "frontFuture",
            "back_future",
            "backFuture",
            "constant_duration",
            "constantDuration",
            "status",
            "rate_quote_conversion",
            "rateQuoteConversion",
            "forecast",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            ComputedCdf,
            Exchange,
            FrontFuture,
            BackFuture,
            ConstantDuration,
            Status,
            RateQuoteConversion,
            Forecast,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "computedCdf" | "computed_cdf" => Ok(GeneratedField::ComputedCdf),
                            "exchange" => Ok(GeneratedField::Exchange),
                            "frontFuture" | "front_future" => Ok(GeneratedField::FrontFuture),
                            "backFuture" | "back_future" => Ok(GeneratedField::BackFuture),
                            "constantDuration" | "constant_duration" => Ok(GeneratedField::ConstantDuration),
                            "status" => Ok(GeneratedField::Status),
                            "rateQuoteConversion" | "rate_quote_conversion" => Ok(GeneratedField::RateQuoteConversion),
                            "forecast" => Ok(GeneratedField::Forecast),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ConstantDurationFuture;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.ConstantDurationFuture")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ConstantDurationFuture, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut computed_cdf__ = None;
                let mut exchange__ = None;
                let mut front_future__ = None;
                let mut back_future__ = None;
                let mut constant_duration__ = None;
                let mut status__ = None;
                let mut rate_quote_conversion__ = None;
                let mut forecast__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::ComputedCdf => {
                            if computed_cdf__.is_some() {
                                return Err(serde::de::Error::duplicate_field("computedCdf"));
                            }
                            computed_cdf__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Exchange => {
                            if exchange__.is_some() {
                                return Err(serde::de::Error::duplicate_field("exchange"));
                            }
                            exchange__ = Some(map_.next_value()?);
                        }
                        GeneratedField::FrontFuture => {
                            if front_future__.is_some() {
                                return Err(serde::de::Error::duplicate_field("frontFuture"));
                            }
                            front_future__ = map_.next_value()?;
                        }
                        GeneratedField::BackFuture => {
                            if back_future__.is_some() {
                                return Err(serde::de::Error::duplicate_field("backFuture"));
                            }
                            back_future__ = map_.next_value()?;
                        }
                        GeneratedField::ConstantDuration => {
                            if constant_duration__.is_some() {
                                return Err(serde::de::Error::duplicate_field("constantDuration"));
                            }
                            constant_duration__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Status => {
                            if status__.is_some() {
                                return Err(serde::de::Error::duplicate_field("status"));
                            }
                            status__ = Some(map_.next_value::<ConstantDurationFutureStatus>()? as i32);
                        }
                        GeneratedField::RateQuoteConversion => {
                            if rate_quote_conversion__.is_some() {
                                return Err(serde::de::Error::duplicate_field("rateQuoteConversion"));
                            }
                            rate_quote_conversion__ = map_.next_value()?;
                        }
                        GeneratedField::Forecast => {
                            if forecast__.is_some() {
                                return Err(serde::de::Error::duplicate_field("forecast"));
                            }
                            forecast__ = map_.next_value()?;
                        }
                    }
                }
                Ok(ConstantDurationFuture {
                    computed_cdf: computed_cdf__.unwrap_or_default(),
                    exchange: exchange__.unwrap_or_default(),
                    front_future: front_future__,
                    back_future: back_future__,
                    constant_duration: constant_duration__.unwrap_or_default(),
                    status: status__.unwrap_or_default(),
                    rate_quote_conversion: rate_quote_conversion__,
                    forecast: forecast__,
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.ConstantDurationFuture", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ConstantDurationFutureDetail {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.symbol.is_empty() {
            len += 1;
        }
        if self.price != 0. {
            len += 1;
        }
        if self.expiry.is_some() {
            len += 1;
        }
        if self.timestamp.is_some() {
            len += 1;
        }
        if self.weight != 0. {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.ConstantDurationFutureDetail", len)?;
        if !self.symbol.is_empty() {
            struct_ser.serialize_field("symbol", &self.symbol)?;
        }
        if self.price != 0. {
            struct_ser.serialize_field("price", &self.price)?;
        }
        if let Some(v) = self.expiry.as_ref() {
            struct_ser.serialize_field("expiry", v)?;
        }
        if let Some(v) = self.timestamp.as_ref() {
            struct_ser.serialize_field("timestamp", v)?;
        }
        if self.weight != 0. {
            struct_ser.serialize_field("weight", &self.weight)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ConstantDurationFutureDetail {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "symbol",
            "price",
            "expiry",
            "timestamp",
            "weight",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Symbol,
            Price,
            Expiry,
            Timestamp,
            Weight,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "symbol" => Ok(GeneratedField::Symbol),
                            "price" => Ok(GeneratedField::Price),
                            "expiry" => Ok(GeneratedField::Expiry),
                            "timestamp" => Ok(GeneratedField::Timestamp),
                            "weight" => Ok(GeneratedField::Weight),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ConstantDurationFutureDetail;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.ConstantDurationFutureDetail")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ConstantDurationFutureDetail, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut symbol__ = None;
                let mut price__ = None;
                let mut expiry__ = None;
                let mut timestamp__ = None;
                let mut weight__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Symbol => {
                            if symbol__.is_some() {
                                return Err(serde::de::Error::duplicate_field("symbol"));
                            }
                            symbol__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Price => {
                            if price__.is_some() {
                                return Err(serde::de::Error::duplicate_field("price"));
                            }
                            price__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Expiry => {
                            if expiry__.is_some() {
                                return Err(serde::de::Error::duplicate_field("expiry"));
                            }
                            expiry__ = map_.next_value()?;
                        }
                        GeneratedField::Timestamp => {
                            if timestamp__.is_some() {
                                return Err(serde::de::Error::duplicate_field("timestamp"));
                            }
                            timestamp__ = map_.next_value()?;
                        }
                        GeneratedField::Weight => {
                            if weight__.is_some() {
                                return Err(serde::de::Error::duplicate_field("weight"));
                            }
                            weight__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                    }
                }
                Ok(ConstantDurationFutureDetail {
                    symbol: symbol__.unwrap_or_default(),
                    price: price__.unwrap_or_default(),
                    expiry: expiry__,
                    timestamp: timestamp__,
                    weight: weight__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.ConstantDurationFutureDetail", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ConstantDurationFutureForecast {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.exchange.is_empty() {
            len += 1;
        }
        if self.future_date.is_some() {
            len += 1;
        }
        if self.front_future.is_some() {
            len += 1;
        }
        if self.back_future.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.ConstantDurationFutureForecast", len)?;
        if !self.exchange.is_empty() {
            struct_ser.serialize_field("exchange", &self.exchange)?;
        }
        if let Some(v) = self.future_date.as_ref() {
            struct_ser.serialize_field("futureDate", v)?;
        }
        if let Some(v) = self.front_future.as_ref() {
            struct_ser.serialize_field("frontFuture", v)?;
        }
        if let Some(v) = self.back_future.as_ref() {
            struct_ser.serialize_field("backFuture", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ConstantDurationFutureForecast {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "exchange",
            "future_date",
            "futureDate",
            "front_future",
            "frontFuture",
            "back_future",
            "backFuture",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Exchange,
            FutureDate,
            FrontFuture,
            BackFuture,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "exchange" => Ok(GeneratedField::Exchange),
                            "futureDate" | "future_date" => Ok(GeneratedField::FutureDate),
                            "frontFuture" | "front_future" => Ok(GeneratedField::FrontFuture),
                            "backFuture" | "back_future" => Ok(GeneratedField::BackFuture),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ConstantDurationFutureForecast;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.ConstantDurationFutureForecast")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ConstantDurationFutureForecast, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut exchange__ = None;
                let mut future_date__ = None;
                let mut front_future__ = None;
                let mut back_future__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Exchange => {
                            if exchange__.is_some() {
                                return Err(serde::de::Error::duplicate_field("exchange"));
                            }
                            exchange__ = Some(map_.next_value()?);
                        }
                        GeneratedField::FutureDate => {
                            if future_date__.is_some() {
                                return Err(serde::de::Error::duplicate_field("futureDate"));
                            }
                            future_date__ = map_.next_value()?;
                        }
                        GeneratedField::FrontFuture => {
                            if front_future__.is_some() {
                                return Err(serde::de::Error::duplicate_field("frontFuture"));
                            }
                            front_future__ = map_.next_value()?;
                        }
                        GeneratedField::BackFuture => {
                            if back_future__.is_some() {
                                return Err(serde::de::Error::duplicate_field("backFuture"));
                            }
                            back_future__ = map_.next_value()?;
                        }
                    }
                }
                Ok(ConstantDurationFutureForecast {
                    exchange: exchange__.unwrap_or_default(),
                    future_date: future_date__,
                    front_future: front_future__,
                    back_future: back_future__,
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.ConstantDurationFutureForecast", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ConstantDurationFutureStatus {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::CdfUnknown => "CDF_UNKNOWN",
            Self::CdfSuccess => "CDF_SUCCESS",
            Self::CdfError => "CDF_ERROR",
            Self::CdfNoFuture => "CDF_NO_FUTURE",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for ConstantDurationFutureStatus {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "CDF_UNKNOWN",
            "CDF_SUCCESS",
            "CDF_ERROR",
            "CDF_NO_FUTURE",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ConstantDurationFutureStatus;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(formatter, "expected one of: {:?}", &FIELDS)
            }

            fn visit_i64<E>(self, v: i64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Signed(v), &self)
                    })
            }

            fn visit_u64<E>(self, v: u64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Unsigned(v), &self)
                    })
            }

            fn visit_str<E>(self, value: &str) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                match value {
                    "CDF_UNKNOWN" => Ok(ConstantDurationFutureStatus::CdfUnknown),
                    "CDF_SUCCESS" => Ok(ConstantDurationFutureStatus::CdfSuccess),
                    "CDF_ERROR" => Ok(ConstantDurationFutureStatus::CdfError),
                    "CDF_NO_FUTURE" => Ok(ConstantDurationFutureStatus::CdfNoFuture),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for CostV2 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.fee.is_empty() {
            len += 1;
        }
        if self.instrument.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.CostV2", len)?;
        if !self.fee.is_empty() {
            struct_ser.serialize_field("fee", &self.fee)?;
        }
        if let Some(v) = self.instrument.as_ref() {
            struct_ser.serialize_field("instrument", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CostV2 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "fee",
            "instrument",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Fee,
            Instrument,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "fee" => Ok(GeneratedField::Fee),
                            "instrument" => Ok(GeneratedField::Instrument),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CostV2;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.CostV2")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CostV2, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut fee__ = None;
                let mut instrument__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Fee => {
                            if fee__.is_some() {
                                return Err(serde::de::Error::duplicate_field("fee"));
                            }
                            fee__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Instrument => {
                            if instrument__.is_some() {
                                return Err(serde::de::Error::duplicate_field("instrument"));
                            }
                            instrument__ = map_.next_value()?;
                        }
                    }
                }
                Ok(CostV2 {
                    fee: fee__.unwrap_or_default(),
                    instrument: instrument__,
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.CostV2", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for DataInterval {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.start_time.is_some() {
            len += 1;
        }
        if self.end_time.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.DataInterval", len)?;
        if let Some(v) = self.start_time.as_ref() {
            struct_ser.serialize_field("startTime", v)?;
        }
        if let Some(v) = self.end_time.as_ref() {
            struct_ser.serialize_field("endTime", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for DataInterval {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "start_time",
            "startTime",
            "end_time",
            "endTime",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            StartTime,
            EndTime,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "startTime" | "start_time" => Ok(GeneratedField::StartTime),
                            "endTime" | "end_time" => Ok(GeneratedField::EndTime),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = DataInterval;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.DataInterval")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<DataInterval, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut start_time__ = None;
                let mut end_time__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::StartTime => {
                            if start_time__.is_some() {
                                return Err(serde::de::Error::duplicate_field("startTime"));
                            }
                            start_time__ = map_.next_value()?;
                        }
                        GeneratedField::EndTime => {
                            if end_time__.is_some() {
                                return Err(serde::de::Error::duplicate_field("endTime"));
                            }
                            end_time__ = map_.next_value()?;
                        }
                    }
                }
                Ok(DataInterval {
                    start_time: start_time__,
                    end_time: end_time__,
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.DataInterval", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ExchangeBookSource {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.exchange.is_empty() {
            len += 1;
        }
        if !self.snapshot_sequence_id.is_empty() {
            len += 1;
        }
        if !self.last_sequence_id.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.ExchangeBookSource", len)?;
        if !self.exchange.is_empty() {
            struct_ser.serialize_field("exchange", &self.exchange)?;
        }
        if !self.snapshot_sequence_id.is_empty() {
            struct_ser.serialize_field("snapshotSequenceId", &self.snapshot_sequence_id)?;
        }
        if !self.last_sequence_id.is_empty() {
            struct_ser.serialize_field("lastSequenceId", &self.last_sequence_id)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ExchangeBookSource {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "exchange",
            "snapshot_sequence_id",
            "snapshotSequenceId",
            "last_sequence_id",
            "lastSequenceId",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Exchange,
            SnapshotSequenceId,
            LastSequenceId,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "exchange" => Ok(GeneratedField::Exchange),
                            "snapshotSequenceId" | "snapshot_sequence_id" => Ok(GeneratedField::SnapshotSequenceId),
                            "lastSequenceId" | "last_sequence_id" => Ok(GeneratedField::LastSequenceId),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ExchangeBookSource;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.ExchangeBookSource")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ExchangeBookSource, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut exchange__ = None;
                let mut snapshot_sequence_id__ = None;
                let mut last_sequence_id__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Exchange => {
                            if exchange__.is_some() {
                                return Err(serde::de::Error::duplicate_field("exchange"));
                            }
                            exchange__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SnapshotSequenceId => {
                            if snapshot_sequence_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("snapshotSequenceId"));
                            }
                            snapshot_sequence_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::LastSequenceId => {
                            if last_sequence_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("lastSequenceId"));
                            }
                            last_sequence_id__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(ExchangeBookSource {
                    exchange: exchange__.unwrap_or_default(),
                    snapshot_sequence_id: snapshot_sequence_id__.unwrap_or_default(),
                    last_sequence_id: last_sequence_id__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.ExchangeBookSource", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for FallbackInfo {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.fallback_used.is_some() {
            len += 1;
        }
        if self.fallback_source.is_some() {
            len += 1;
        }
        if self.fallback_timestamp.is_some() {
            len += 1;
        }
        if self.fallback_interval.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.FallbackInfo", len)?;
        if let Some(v) = self.fallback_used.as_ref() {
            struct_ser.serialize_field("fallbackUsed", v)?;
        }
        if let Some(v) = self.fallback_source.as_ref() {
            struct_ser.serialize_field("fallbackSource", v)?;
        }
        if let Some(v) = self.fallback_timestamp.as_ref() {
            struct_ser.serialize_field("fallbackTimestamp", v)?;
        }
        if let Some(v) = self.fallback_interval.as_ref() {
            struct_ser.serialize_field("fallbackInterval", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for FallbackInfo {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "fallback_used",
            "fallbackUsed",
            "fallback_source",
            "fallbackSource",
            "fallback_timestamp",
            "fallbackTimestamp",
            "fallback_interval",
            "fallbackInterval",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            FallbackUsed,
            FallbackSource,
            FallbackTimestamp,
            FallbackInterval,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "fallbackUsed" | "fallback_used" => Ok(GeneratedField::FallbackUsed),
                            "fallbackSource" | "fallback_source" => Ok(GeneratedField::FallbackSource),
                            "fallbackTimestamp" | "fallback_timestamp" => Ok(GeneratedField::FallbackTimestamp),
                            "fallbackInterval" | "fallback_interval" => Ok(GeneratedField::FallbackInterval),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = FallbackInfo;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.FallbackInfo")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<FallbackInfo, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut fallback_used__ = None;
                let mut fallback_source__ = None;
                let mut fallback_timestamp__ = None;
                let mut fallback_interval__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::FallbackUsed => {
                            if fallback_used__.is_some() {
                                return Err(serde::de::Error::duplicate_field("fallbackUsed"));
                            }
                            fallback_used__ = map_.next_value()?;
                        }
                        GeneratedField::FallbackSource => {
                            if fallback_source__.is_some() {
                                return Err(serde::de::Error::duplicate_field("fallbackSource"));
                            }
                            fallback_source__ = map_.next_value()?;
                        }
                        GeneratedField::FallbackTimestamp => {
                            if fallback_timestamp__.is_some() {
                                return Err(serde::de::Error::duplicate_field("fallbackTimestamp"));
                            }
                            fallback_timestamp__ = map_.next_value()?;
                        }
                        GeneratedField::FallbackInterval => {
                            if fallback_interval__.is_some() {
                                return Err(serde::de::Error::duplicate_field("fallbackInterval"));
                            }
                            fallback_interval__ = map_.next_value()?;
                        }
                    }
                }
                Ok(FallbackInfo {
                    fallback_used: fallback_used__,
                    fallback_source: fallback_source__,
                    fallback_timestamp: fallback_timestamp__,
                    fallback_interval: fallback_interval__,
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.FallbackInfo", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for IndexObRateDetail {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.parameters.is_some() {
            len += 1;
        }
        if !self.data.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.IndexOBRateDetail", len)?;
        if let Some(v) = self.parameters.as_ref() {
            struct_ser.serialize_field("parameters", v)?;
        }
        if !self.data.is_empty() {
            struct_ser.serialize_field("data", &self.data)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for IndexObRateDetail {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "parameters",
            "data",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Parameters,
            Data,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "parameters" => Ok(GeneratedField::Parameters),
                            "data" => Ok(GeneratedField::Data),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = IndexObRateDetail;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.IndexOBRateDetail")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<IndexObRateDetail, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut parameters__ = None;
                let mut data__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Parameters => {
                            if parameters__.is_some() {
                                return Err(serde::de::Error::duplicate_field("parameters"));
                            }
                            parameters__ = map_.next_value()?;
                        }
                        GeneratedField::Data => {
                            if data__.is_some() {
                                return Err(serde::de::Error::duplicate_field("data"));
                            }
                            data__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(IndexObRateDetail {
                    parameters: parameters__,
                    data: data__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.IndexOBRateDetail", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for IndexObRateGridPoint {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.v != 0. {
            len += 1;
        }
        if self.mid_pv != 0. {
            len += 1;
        }
        if self.weight != 0. {
            len += 1;
        }
        if self.weighted_price != 0. {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.IndexOBRateGridPoint", len)?;
        if self.v != 0. {
            struct_ser.serialize_field("v", &self.v)?;
        }
        if self.mid_pv != 0. {
            struct_ser.serialize_field("midPv", &self.mid_pv)?;
        }
        if self.weight != 0. {
            struct_ser.serialize_field("weight", &self.weight)?;
        }
        if self.weighted_price != 0. {
            struct_ser.serialize_field("weightedPrice", &self.weighted_price)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for IndexObRateGridPoint {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "v",
            "mid_pv",
            "midPv",
            "weight",
            "weighted_price",
            "weightedPrice",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            V,
            MidPv,
            Weight,
            WeightedPrice,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "v" => Ok(GeneratedField::V),
                            "midPv" | "mid_pv" => Ok(GeneratedField::MidPv),
                            "weight" => Ok(GeneratedField::Weight),
                            "weightedPrice" | "weighted_price" => Ok(GeneratedField::WeightedPrice),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = IndexObRateGridPoint;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.IndexOBRateGridPoint")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<IndexObRateGridPoint, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut v__ = None;
                let mut mid_pv__ = None;
                let mut weight__ = None;
                let mut weighted_price__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::V => {
                            if v__.is_some() {
                                return Err(serde::de::Error::duplicate_field("v"));
                            }
                            v__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::MidPv => {
                            if mid_pv__.is_some() {
                                return Err(serde::de::Error::duplicate_field("midPv"));
                            }
                            mid_pv__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Weight => {
                            if weight__.is_some() {
                                return Err(serde::de::Error::duplicate_field("weight"));
                            }
                            weight__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::WeightedPrice => {
                            if weighted_price__.is_some() {
                                return Err(serde::de::Error::duplicate_field("weightedPrice"));
                            }
                            weighted_price__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                    }
                }
                Ok(IndexObRateGridPoint {
                    v: v__.unwrap_or_default(),
                    mid_pv: mid_pv__.unwrap_or_default(),
                    weight: weight__.unwrap_or_default(),
                    weighted_price: weighted_price__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.IndexOBRateGridPoint", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for IndexObRateParameters {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.utilized_depth != 0. {
            len += 1;
        }
        if self.lambda != 0. {
            len += 1;
        }
        if self.nf != 0. {
            len += 1;
        }
        if self.spacing != 0. {
            len += 1;
        }
        if self.deviation_from_mid != 0. {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.IndexOBRateParameters", len)?;
        if self.utilized_depth != 0. {
            struct_ser.serialize_field("utilizedDepth", &self.utilized_depth)?;
        }
        if self.lambda != 0. {
            struct_ser.serialize_field("lambda", &self.lambda)?;
        }
        if self.nf != 0. {
            struct_ser.serialize_field("nf", &self.nf)?;
        }
        if self.spacing != 0. {
            struct_ser.serialize_field("spacing", &self.spacing)?;
        }
        if self.deviation_from_mid != 0. {
            struct_ser.serialize_field("deviationFromMid", &self.deviation_from_mid)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for IndexObRateParameters {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "utilized_depth",
            "utilizedDepth",
            "lambda",
            "nf",
            "spacing",
            "deviation_from_mid",
            "deviationFromMid",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            UtilizedDepth,
            Lambda,
            Nf,
            Spacing,
            DeviationFromMid,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "utilizedDepth" | "utilized_depth" => Ok(GeneratedField::UtilizedDepth),
                            "lambda" => Ok(GeneratedField::Lambda),
                            "nf" => Ok(GeneratedField::Nf),
                            "spacing" => Ok(GeneratedField::Spacing),
                            "deviationFromMid" | "deviation_from_mid" => Ok(GeneratedField::DeviationFromMid),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = IndexObRateParameters;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.IndexOBRateParameters")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<IndexObRateParameters, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut utilized_depth__ = None;
                let mut lambda__ = None;
                let mut nf__ = None;
                let mut spacing__ = None;
                let mut deviation_from_mid__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::UtilizedDepth => {
                            if utilized_depth__.is_some() {
                                return Err(serde::de::Error::duplicate_field("utilizedDepth"));
                            }
                            utilized_depth__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Lambda => {
                            if lambda__.is_some() {
                                return Err(serde::de::Error::duplicate_field("lambda"));
                            }
                            lambda__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Nf => {
                            if nf__.is_some() {
                                return Err(serde::de::Error::duplicate_field("nf"));
                            }
                            nf__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Spacing => {
                            if spacing__.is_some() {
                                return Err(serde::de::Error::duplicate_field("spacing"));
                            }
                            spacing__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::DeviationFromMid => {
                            if deviation_from_mid__.is_some() {
                                return Err(serde::de::Error::duplicate_field("deviationFromMid"));
                            }
                            deviation_from_mid__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                    }
                }
                Ok(IndexObRateParameters {
                    utilized_depth: utilized_depth__.unwrap_or_default(),
                    lambda: lambda__.unwrap_or_default(),
                    nf: nf__.unwrap_or_default(),
                    spacing: spacing__.unwrap_or_default(),
                    deviation_from_mid: deviation_from_mid__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.IndexOBRateParameters", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for InstrumentCriteria {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.exchange.is_empty() {
            len += 1;
        }
        if !self.instrument_class.is_empty() {
            len += 1;
        }
        if !self.code.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.InstrumentCriteria", len)?;
        if !self.exchange.is_empty() {
            struct_ser.serialize_field("exchange", &self.exchange)?;
        }
        if !self.instrument_class.is_empty() {
            struct_ser.serialize_field("instrumentClass", &self.instrument_class)?;
        }
        if !self.code.is_empty() {
            struct_ser.serialize_field("code", &self.code)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for InstrumentCriteria {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "exchange",
            "instrument_class",
            "instrumentClass",
            "code",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Exchange,
            InstrumentClass,
            Code,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "exchange" => Ok(GeneratedField::Exchange),
                            "instrumentClass" | "instrument_class" => Ok(GeneratedField::InstrumentClass),
                            "code" => Ok(GeneratedField::Code),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = InstrumentCriteria;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.InstrumentCriteria")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<InstrumentCriteria, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut exchange__ = None;
                let mut instrument_class__ = None;
                let mut code__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Exchange => {
                            if exchange__.is_some() {
                                return Err(serde::de::Error::duplicate_field("exchange"));
                            }
                            exchange__ = Some(map_.next_value()?);
                        }
                        GeneratedField::InstrumentClass => {
                            if instrument_class__.is_some() {
                                return Err(serde::de::Error::duplicate_field("instrumentClass"));
                            }
                            instrument_class__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Code => {
                            if code__.is_some() {
                                return Err(serde::de::Error::duplicate_field("code"));
                            }
                            code__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(InstrumentCriteria {
                    exchange: exchange__.unwrap_or_default(),
                    instrument_class: instrument_class__.unwrap_or_default(),
                    code: code__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.InstrumentCriteria", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for InstrumentIdV2 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.admin.is_empty() {
            len += 1;
        }
        if !self.id.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.InstrumentIdV2", len)?;
        if !self.admin.is_empty() {
            struct_ser.serialize_field("admin", &self.admin)?;
        }
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for InstrumentIdV2 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "admin",
            "id",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Admin,
            Id,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "admin" => Ok(GeneratedField::Admin),
                            "id" => Ok(GeneratedField::Id),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = InstrumentIdV2;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.InstrumentIdV2")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<InstrumentIdV2, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut admin__ = None;
                let mut id__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Admin => {
                            if admin__.is_some() {
                                return Err(serde::de::Error::duplicate_field("admin"));
                            }
                            admin__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(InstrumentIdV2 {
                    admin: admin__.unwrap_or_default(),
                    id: id__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.InstrumentIdV2", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for KaikoStatus {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unknown => "KAIKO_STATUS_UNKNOWN",
            Self::Open => "KAIKO_STATUS_OPEN",
            Self::Halted => "KAIKO_STATUS_HALTED",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for KaikoStatus {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "KAIKO_STATUS_UNKNOWN",
            "KAIKO_STATUS_OPEN",
            "KAIKO_STATUS_HALTED",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = KaikoStatus;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(formatter, "expected one of: {:?}", &FIELDS)
            }

            fn visit_i64<E>(self, v: i64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Signed(v), &self)
                    })
            }

            fn visit_u64<E>(self, v: u64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Unsigned(v), &self)
                    })
            }

            fn visit_str<E>(self, value: &str) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                match value {
                    "KAIKO_STATUS_UNKNOWN" => Ok(KaikoStatus::Unknown),
                    "KAIKO_STATUS_OPEN" => Ok(KaikoStatus::Open),
                    "KAIKO_STATUS_HALTED" => Ok(KaikoStatus::Halted),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for Order {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.amount != 0. {
            len += 1;
        }
        if self.price != 0. {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.Order", len)?;
        if self.amount != 0. {
            struct_ser.serialize_field("amount", &self.amount)?;
        }
        if self.price != 0. {
            struct_ser.serialize_field("price", &self.price)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for Order {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "amount",
            "price",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Amount,
            Price,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "amount" => Ok(GeneratedField::Amount),
                            "price" => Ok(GeneratedField::Price),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = Order;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.Order")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<Order, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut amount__ = None;
                let mut price__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Amount => {
                            if amount__.is_some() {
                                return Err(serde::de::Error::duplicate_field("amount"));
                            }
                            amount__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Price => {
                            if price__.is_some() {
                                return Err(serde::de::Error::duplicate_field("price"));
                            }
                            price__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                    }
                }
                Ok(Order {
                    amount: amount__.unwrap_or_default(),
                    price: price__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.Order", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for QuarantineCause {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unknown => "QUARANTINE_CAUSE_UNKNOWN",
            Self::Held => "QUARANTINE_CAUSE_HELD",
            Self::Auto => "QUARANTINE_CAUSE_AUTO",
            Self::Invalid => "QUARANTINE_CAUSE_INVALID",
            Self::Upstream => "QUARANTINE_CAUSE_UPSTREAM",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for QuarantineCause {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "QUARANTINE_CAUSE_UNKNOWN",
            "QUARANTINE_CAUSE_HELD",
            "QUARANTINE_CAUSE_AUTO",
            "QUARANTINE_CAUSE_INVALID",
            "QUARANTINE_CAUSE_UPSTREAM",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = QuarantineCause;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(formatter, "expected one of: {:?}", &FIELDS)
            }

            fn visit_i64<E>(self, v: i64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Signed(v), &self)
                    })
            }

            fn visit_u64<E>(self, v: u64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Unsigned(v), &self)
                    })
            }

            fn visit_str<E>(self, value: &str) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                match value {
                    "QUARANTINE_CAUSE_UNKNOWN" => Ok(QuarantineCause::Unknown),
                    "QUARANTINE_CAUSE_HELD" => Ok(QuarantineCause::Held),
                    "QUARANTINE_CAUSE_AUTO" => Ok(QuarantineCause::Auto),
                    "QUARANTINE_CAUSE_INVALID" => Ok(QuarantineCause::Invalid),
                    "QUARANTINE_CAUSE_UPSTREAM" => Ok(QuarantineCause::Upstream),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for RateQuoteConversion {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.index.is_empty() {
            len += 1;
        }
        if self.value != 0. {
            len += 1;
        }
        if self.timestamp.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.RateQuoteConversion", len)?;
        if !self.index.is_empty() {
            struct_ser.serialize_field("index", &self.index)?;
        }
        if self.value != 0. {
            struct_ser.serialize_field("value", &self.value)?;
        }
        if let Some(v) = self.timestamp.as_ref() {
            struct_ser.serialize_field("timestamp", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for RateQuoteConversion {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "index",
            "value",
            "timestamp",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Index,
            Value,
            Timestamp,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "index" => Ok(GeneratedField::Index),
                            "value" => Ok(GeneratedField::Value),
                            "timestamp" => Ok(GeneratedField::Timestamp),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = RateQuoteConversion;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.RateQuoteConversion")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<RateQuoteConversion, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut index__ = None;
                let mut value__ = None;
                let mut timestamp__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Index => {
                            if index__.is_some() {
                                return Err(serde::de::Error::duplicate_field("index"));
                            }
                            index__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Value => {
                            if value__.is_some() {
                                return Err(serde::de::Error::duplicate_field("value"));
                            }
                            value__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Timestamp => {
                            if timestamp__.is_some() {
                                return Err(serde::de::Error::duplicate_field("timestamp"));
                            }
                            timestamp__ = map_.next_value()?;
                        }
                    }
                }
                Ok(RateQuoteConversion {
                    index: index__.unwrap_or_default(),
                    value: value__.unwrap_or_default(),
                    timestamp: timestamp__,
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.RateQuoteConversion", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for SignedPayloadV2 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.published_at.is_empty() {
            len += 1;
        }
        if !self.expires_at.is_empty() {
            len += 1;
        }
        if self.cost.is_some() {
            len += 1;
        }
        if !self.payee.is_empty() {
            len += 1;
        }
        if !self.schema_version.is_empty() {
            len += 1;
        }
        if !self.feed_id.is_empty() {
            len += 1;
        }
        if !self.price.is_empty() {
            len += 1;
        }
        if !self.price_time.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.SignedPayloadV2", len)?;
        if !self.published_at.is_empty() {
            struct_ser.serialize_field("publishedAt", &self.published_at)?;
        }
        if !self.expires_at.is_empty() {
            struct_ser.serialize_field("expiresAt", &self.expires_at)?;
        }
        if let Some(v) = self.cost.as_ref() {
            struct_ser.serialize_field("cost", v)?;
        }
        if !self.payee.is_empty() {
            struct_ser.serialize_field("payee", &self.payee)?;
        }
        if !self.schema_version.is_empty() {
            struct_ser.serialize_field("schemaVersion", &self.schema_version)?;
        }
        if !self.feed_id.is_empty() {
            struct_ser.serialize_field("feedId", &self.feed_id)?;
        }
        if !self.price.is_empty() {
            struct_ser.serialize_field("price", &self.price)?;
        }
        if !self.price_time.is_empty() {
            struct_ser.serialize_field("priceTime", &self.price_time)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for SignedPayloadV2 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "publishedAt",
            "expiresAt",
            "cost",
            "payee",
            "schemaVersion",
            "feedId",
            "price",
            "priceTime",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            PublishedAt,
            ExpiresAt,
            Cost,
            Payee,
            SchemaVersion,
            FeedId,
            Price,
            PriceTime,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "publishedAt" => Ok(GeneratedField::PublishedAt),
                            "expiresAt" => Ok(GeneratedField::ExpiresAt),
                            "cost" => Ok(GeneratedField::Cost),
                            "payee" => Ok(GeneratedField::Payee),
                            "schemaVersion" => Ok(GeneratedField::SchemaVersion),
                            "feedId" => Ok(GeneratedField::FeedId),
                            "price" => Ok(GeneratedField::Price),
                            "priceTime" => Ok(GeneratedField::PriceTime),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = SignedPayloadV2;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.SignedPayloadV2")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<SignedPayloadV2, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut published_at__ = None;
                let mut expires_at__ = None;
                let mut cost__ = None;
                let mut payee__ = None;
                let mut schema_version__ = None;
                let mut feed_id__ = None;
                let mut price__ = None;
                let mut price_time__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::PublishedAt => {
                            if published_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("publishedAt"));
                            }
                            published_at__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ExpiresAt => {
                            if expires_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("expiresAt"));
                            }
                            expires_at__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Cost => {
                            if cost__.is_some() {
                                return Err(serde::de::Error::duplicate_field("cost"));
                            }
                            cost__ = map_.next_value()?;
                        }
                        GeneratedField::Payee => {
                            if payee__.is_some() {
                                return Err(serde::de::Error::duplicate_field("payee"));
                            }
                            payee__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SchemaVersion => {
                            if schema_version__.is_some() {
                                return Err(serde::de::Error::duplicate_field("schemaVersion"));
                            }
                            schema_version__ = Some(map_.next_value()?);
                        }
                        GeneratedField::FeedId => {
                            if feed_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("feedId"));
                            }
                            feed_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Price => {
                            if price__.is_some() {
                                return Err(serde::de::Error::duplicate_field("price"));
                            }
                            price__ = Some(map_.next_value()?);
                        }
                        GeneratedField::PriceTime => {
                            if price_time__.is_some() {
                                return Err(serde::de::Error::duplicate_field("priceTime"));
                            }
                            price_time__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(SignedPayloadV2 {
                    published_at: published_at__.unwrap_or_default(),
                    expires_at: expires_at__.unwrap_or_default(),
                    cost: cost__,
                    payee: payee__.unwrap_or_default(),
                    schema_version: schema_version__.unwrap_or_default(),
                    feed_id: feed_id__.unwrap_or_default(),
                    price: price__.unwrap_or_default(),
                    price_time: price_time__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.SignedPayloadV2", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for SortCriteria {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::SortUnknown => "SORT_UNKNOWN",
            Self::Asc => "ASC",
            Self::Desc => "DESC",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for SortCriteria {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "SORT_UNKNOWN",
            "ASC",
            "DESC",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = SortCriteria;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(formatter, "expected one of: {:?}", &FIELDS)
            }

            fn visit_i64<E>(self, v: i64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Signed(v), &self)
                    })
            }

            fn visit_u64<E>(self, v: u64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Unsigned(v), &self)
                    })
            }

            fn visit_str<E>(self, value: &str) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                match value {
                    "SORT_UNKNOWN" => Ok(SortCriteria::SortUnknown),
                    "ASC" => Ok(SortCriteria::Asc),
                    "DESC" => Ok(SortCriteria::Desc),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for Source {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.data.is_empty() {
            len += 1;
        }
        if !self.price.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.Source", len)?;
        if !self.data.is_empty() {
            struct_ser.serialize_field("data", &self.data)?;
        }
        if !self.price.is_empty() {
            struct_ser.serialize_field("price", &self.price)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for Source {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "data",
            "price",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Data,
            Price,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "data" => Ok(GeneratedField::Data),
                            "price" => Ok(GeneratedField::Price),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = Source;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.Source")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<Source, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut data__ = None;
                let mut price__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Data => {
                            if data__.is_some() {
                                return Err(serde::de::Error::duplicate_field("data"));
                            }
                            data__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Price => {
                            if price__.is_some() {
                                return Err(serde::de::Error::duplicate_field("price"));
                            }
                            price__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(Source {
                    data: data__.unwrap_or_default(),
                    price: price__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.Source", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for SourceData {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.exchange_code.is_empty() {
            len += 1;
        }
        if self.count != 0 {
            len += 1;
        }
        if !self.price.is_empty() {
            len += 1;
        }
        if !self.volume.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.SourceData", len)?;
        if !self.exchange_code.is_empty() {
            struct_ser.serialize_field("exchangeCode", &self.exchange_code)?;
        }
        if self.count != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("count", ToString::to_string(&self.count).as_str())?;
        }
        if !self.price.is_empty() {
            struct_ser.serialize_field("price", &self.price)?;
        }
        if !self.volume.is_empty() {
            struct_ser.serialize_field("volume", &self.volume)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for SourceData {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "exchange_code",
            "exchangeCode",
            "count",
            "price",
            "volume",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            ExchangeCode,
            Count,
            Price,
            Volume,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "exchangeCode" | "exchange_code" => Ok(GeneratedField::ExchangeCode),
                            "count" => Ok(GeneratedField::Count),
                            "price" => Ok(GeneratedField::Price),
                            "volume" => Ok(GeneratedField::Volume),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = SourceData;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.SourceData")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<SourceData, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut exchange_code__ = None;
                let mut count__ = None;
                let mut price__ = None;
                let mut volume__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::ExchangeCode => {
                            if exchange_code__.is_some() {
                                return Err(serde::de::Error::duplicate_field("exchangeCode"));
                            }
                            exchange_code__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Count => {
                            if count__.is_some() {
                                return Err(serde::de::Error::duplicate_field("count"));
                            }
                            count__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Price => {
                            if price__.is_some() {
                                return Err(serde::de::Error::duplicate_field("price"));
                            }
                            price__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Volume => {
                            if volume__.is_some() {
                                return Err(serde::de::Error::duplicate_field("volume"));
                            }
                            volume__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(SourceData {
                    exchange_code: exchange_code__.unwrap_or_default(),
                    count: count__.unwrap_or_default(),
                    price: price__.unwrap_or_default(),
                    volume: volume__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.SourceData", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StakingRatesApr {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.name.is_empty() {
            len += 1;
        }
        if self.value != 0. {
            len += 1;
        }
        if self.forward_filled {
            len += 1;
        }
        if self.ts_event.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StakingRatesApr", len)?;
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if self.value != 0. {
            struct_ser.serialize_field("value", &self.value)?;
        }
        if self.forward_filled {
            struct_ser.serialize_field("forwardFilled", &self.forward_filled)?;
        }
        if let Some(v) = self.ts_event.as_ref() {
            struct_ser.serialize_field("tsEvent", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StakingRatesApr {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "name",
            "value",
            "forward_filled",
            "forwardFilled",
            "ts_event",
            "tsEvent",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Name,
            Value,
            ForwardFilled,
            TsEvent,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "name" => Ok(GeneratedField::Name),
                            "value" => Ok(GeneratedField::Value),
                            "forwardFilled" | "forward_filled" => Ok(GeneratedField::ForwardFilled),
                            "tsEvent" | "ts_event" => Ok(GeneratedField::TsEvent),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StakingRatesApr;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StakingRatesApr")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StakingRatesApr, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut name__ = None;
                let mut value__ = None;
                let mut forward_filled__ = None;
                let mut ts_event__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Value => {
                            if value__.is_some() {
                                return Err(serde::de::Error::duplicate_field("value"));
                            }
                            value__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::ForwardFilled => {
                            if forward_filled__.is_some() {
                                return Err(serde::de::Error::duplicate_field("forwardFilled"));
                            }
                            forward_filled__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TsEvent => {
                            if ts_event__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tsEvent"));
                            }
                            ts_event__ = map_.next_value()?;
                        }
                    }
                }
                Ok(StakingRatesApr {
                    name: name__.unwrap_or_default(),
                    value: value__.unwrap_or_default(),
                    forward_filled: forward_filled__.unwrap_or_default(),
                    ts_event: ts_event__,
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StakingRatesApr", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StakingRatesComposition {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.quantity.is_some() {
            len += 1;
        }
        if self.underlying_price.is_some() {
            len += 1;
        }
        if self.apr.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StakingRatesComposition", len)?;
        if let Some(v) = self.quantity.as_ref() {
            struct_ser.serialize_field("quantity", v)?;
        }
        if let Some(v) = self.underlying_price.as_ref() {
            struct_ser.serialize_field("underlyingPrice", v)?;
        }
        if let Some(v) = self.apr.as_ref() {
            struct_ser.serialize_field("apr", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StakingRatesComposition {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "quantity",
            "underlying_price",
            "underlyingPrice",
            "apr",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Quantity,
            UnderlyingPrice,
            Apr,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "quantity" => Ok(GeneratedField::Quantity),
                            "underlyingPrice" | "underlying_price" => Ok(GeneratedField::UnderlyingPrice),
                            "apr" => Ok(GeneratedField::Apr),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StakingRatesComposition;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StakingRatesComposition")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StakingRatesComposition, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut quantity__ = None;
                let mut underlying_price__ = None;
                let mut apr__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Quantity => {
                            if quantity__.is_some() {
                                return Err(serde::de::Error::duplicate_field("quantity"));
                            }
                            quantity__ = map_.next_value()?;
                        }
                        GeneratedField::UnderlyingPrice => {
                            if underlying_price__.is_some() {
                                return Err(serde::de::Error::duplicate_field("underlyingPrice"));
                            }
                            underlying_price__ = map_.next_value()?;
                        }
                        GeneratedField::Apr => {
                            if apr__.is_some() {
                                return Err(serde::de::Error::duplicate_field("apr"));
                            }
                            apr__ = map_.next_value()?;
                        }
                    }
                }
                Ok(StakingRatesComposition {
                    quantity: quantity__,
                    underlying_price: underlying_price__,
                    apr: apr__,
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StakingRatesComposition", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StakingRatesInterval {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.start_time.is_some() {
            len += 1;
        }
        if self.end_time.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StakingRatesInterval", len)?;
        if let Some(v) = self.start_time.as_ref() {
            struct_ser.serialize_field("startTime", v)?;
        }
        if let Some(v) = self.end_time.as_ref() {
            struct_ser.serialize_field("endTime", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StakingRatesInterval {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "start_time",
            "startTime",
            "end_time",
            "endTime",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            StartTime,
            EndTime,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "startTime" | "start_time" => Ok(GeneratedField::StartTime),
                            "endTime" | "end_time" => Ok(GeneratedField::EndTime),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StakingRatesInterval;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StakingRatesInterval")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StakingRatesInterval, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut start_time__ = None;
                let mut end_time__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::StartTime => {
                            if start_time__.is_some() {
                                return Err(serde::de::Error::duplicate_field("startTime"));
                            }
                            start_time__ = map_.next_value()?;
                        }
                        GeneratedField::EndTime => {
                            if end_time__.is_some() {
                                return Err(serde::de::Error::duplicate_field("endTime"));
                            }
                            end_time__ = map_.next_value()?;
                        }
                    }
                }
                Ok(StakingRatesInterval {
                    start_time: start_time__,
                    end_time: end_time__,
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StakingRatesInterval", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StakingRatesQuantity {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.value != 0. {
            len += 1;
        }
        if self.base_quantity != 0. {
            len += 1;
        }
        if self.utilization_rate != 0. {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StakingRatesQuantity", len)?;
        if self.value != 0. {
            struct_ser.serialize_field("value", &self.value)?;
        }
        if self.base_quantity != 0. {
            struct_ser.serialize_field("baseQuantity", &self.base_quantity)?;
        }
        if self.utilization_rate != 0. {
            struct_ser.serialize_field("utilizationRate", &self.utilization_rate)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StakingRatesQuantity {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "value",
            "base_quantity",
            "baseQuantity",
            "utilization_rate",
            "utilizationRate",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Value,
            BaseQuantity,
            UtilizationRate,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "value" => Ok(GeneratedField::Value),
                            "baseQuantity" | "base_quantity" => Ok(GeneratedField::BaseQuantity),
                            "utilizationRate" | "utilization_rate" => Ok(GeneratedField::UtilizationRate),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StakingRatesQuantity;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StakingRatesQuantity")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StakingRatesQuantity, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut value__ = None;
                let mut base_quantity__ = None;
                let mut utilization_rate__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Value => {
                            if value__.is_some() {
                                return Err(serde::de::Error::duplicate_field("value"));
                            }
                            value__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::BaseQuantity => {
                            if base_quantity__.is_some() {
                                return Err(serde::de::Error::duplicate_field("baseQuantity"));
                            }
                            base_quantity__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::UtilizationRate => {
                            if utilization_rate__.is_some() {
                                return Err(serde::de::Error::duplicate_field("utilizationRate"));
                            }
                            utilization_rate__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                    }
                }
                Ok(StakingRatesQuantity {
                    value: value__.unwrap_or_default(),
                    base_quantity: base_quantity__.unwrap_or_default(),
                    utilization_rate: utilization_rate__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StakingRatesQuantity", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StakingRatesUnderlyingPrice {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.name.is_empty() {
            len += 1;
        }
        if self.price != 0. {
            len += 1;
        }
        if self.ts_event.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StakingRatesUnderlyingPrice", len)?;
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if self.price != 0. {
            struct_ser.serialize_field("price", &self.price)?;
        }
        if let Some(v) = self.ts_event.as_ref() {
            struct_ser.serialize_field("tsEvent", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StakingRatesUnderlyingPrice {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "name",
            "price",
            "ts_event",
            "tsEvent",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Name,
            Price,
            TsEvent,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "name" => Ok(GeneratedField::Name),
                            "price" => Ok(GeneratedField::Price),
                            "tsEvent" | "ts_event" => Ok(GeneratedField::TsEvent),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StakingRatesUnderlyingPrice;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StakingRatesUnderlyingPrice")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StakingRatesUnderlyingPrice, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut name__ = None;
                let mut price__ = None;
                let mut ts_event__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Price => {
                            if price__.is_some() {
                                return Err(serde::de::Error::duplicate_field("price"));
                            }
                            price__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::TsEvent => {
                            if ts_event__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tsEvent"));
                            }
                            ts_event__ = map_.next_value()?;
                        }
                    }
                }
                Ok(StakingRatesUnderlyingPrice {
                    name: name__.unwrap_or_default(),
                    price: price__.unwrap_or_default(),
                    ts_event: ts_event__,
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StakingRatesUnderlyingPrice", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamAggregatedPriceRequestV1 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.instrument_class.is_empty() {
            len += 1;
        }
        if !self.code.is_empty() {
            len += 1;
        }
        if self.interval.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamAggregatedPriceRequestV1", len)?;
        if !self.instrument_class.is_empty() {
            struct_ser.serialize_field("instrumentClass", &self.instrument_class)?;
        }
        if !self.code.is_empty() {
            struct_ser.serialize_field("code", &self.code)?;
        }
        if let Some(v) = self.interval.as_ref() {
            struct_ser.serialize_field("interval", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamAggregatedPriceRequestV1 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "instrument_class",
            "instrumentClass",
            "code",
            "interval",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            InstrumentClass,
            Code,
            Interval,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "instrumentClass" | "instrument_class" => Ok(GeneratedField::InstrumentClass),
                            "code" => Ok(GeneratedField::Code),
                            "interval" => Ok(GeneratedField::Interval),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamAggregatedPriceRequestV1;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamAggregatedPriceRequestV1")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamAggregatedPriceRequestV1, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut instrument_class__ = None;
                let mut code__ = None;
                let mut interval__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::InstrumentClass => {
                            if instrument_class__.is_some() {
                                return Err(serde::de::Error::duplicate_field("instrumentClass"));
                            }
                            instrument_class__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Code => {
                            if code__.is_some() {
                                return Err(serde::de::Error::duplicate_field("code"));
                            }
                            code__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Interval => {
                            if interval__.is_some() {
                                return Err(serde::de::Error::duplicate_field("interval"));
                            }
                            interval__ = map_.next_value()?;
                        }
                    }
                }
                Ok(StreamAggregatedPriceRequestV1 {
                    instrument_class: instrument_class__.unwrap_or_default(),
                    code: code__.unwrap_or_default(),
                    interval: interval__,
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamAggregatedPriceRequestV1", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamAggregatedPriceResponseV1 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.aggregate.is_empty() {
            len += 1;
        }
        if !self.instrument_class.is_empty() {
            len += 1;
        }
        if !self.code.is_empty() {
            len += 1;
        }
        if self.value.is_some() {
            len += 1;
        }
        if self.event_type != 0 {
            len += 1;
        }
        if self.ts_event.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamAggregatedPriceResponseV1", len)?;
        if !self.aggregate.is_empty() {
            struct_ser.serialize_field("aggregate", &self.aggregate)?;
        }
        if !self.instrument_class.is_empty() {
            struct_ser.serialize_field("instrumentClass", &self.instrument_class)?;
        }
        if !self.code.is_empty() {
            struct_ser.serialize_field("code", &self.code)?;
        }
        if let Some(v) = self.value.as_ref() {
            struct_ser.serialize_field("value", v)?;
        }
        if self.event_type != 0 {
            let v = stream_aggregated_price_response_v1::EventType::try_from(self.event_type)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.event_type)))?;
            struct_ser.serialize_field("eventType", &v)?;
        }
        if let Some(v) = self.ts_event.as_ref() {
            struct_ser.serialize_field("tsEvent", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamAggregatedPriceResponseV1 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "aggregate",
            "instrument_class",
            "instrumentClass",
            "code",
            "value",
            "event_type",
            "eventType",
            "ts_event",
            "tsEvent",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Aggregate,
            InstrumentClass,
            Code,
            Value,
            EventType,
            TsEvent,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "aggregate" => Ok(GeneratedField::Aggregate),
                            "instrumentClass" | "instrument_class" => Ok(GeneratedField::InstrumentClass),
                            "code" => Ok(GeneratedField::Code),
                            "value" => Ok(GeneratedField::Value),
                            "eventType" | "event_type" => Ok(GeneratedField::EventType),
                            "tsEvent" | "ts_event" => Ok(GeneratedField::TsEvent),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamAggregatedPriceResponseV1;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamAggregatedPriceResponseV1")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamAggregatedPriceResponseV1, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut aggregate__ = None;
                let mut instrument_class__ = None;
                let mut code__ = None;
                let mut value__ = None;
                let mut event_type__ = None;
                let mut ts_event__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Aggregate => {
                            if aggregate__.is_some() {
                                return Err(serde::de::Error::duplicate_field("aggregate"));
                            }
                            aggregate__ = Some(map_.next_value()?);
                        }
                        GeneratedField::InstrumentClass => {
                            if instrument_class__.is_some() {
                                return Err(serde::de::Error::duplicate_field("instrumentClass"));
                            }
                            instrument_class__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Code => {
                            if code__.is_some() {
                                return Err(serde::de::Error::duplicate_field("code"));
                            }
                            code__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Value => {
                            if value__.is_some() {
                                return Err(serde::de::Error::duplicate_field("value"));
                            }
                            value__ = map_.next_value()?;
                        }
                        GeneratedField::EventType => {
                            if event_type__.is_some() {
                                return Err(serde::de::Error::duplicate_field("eventType"));
                            }
                            event_type__ = Some(map_.next_value::<stream_aggregated_price_response_v1::EventType>()? as i32);
                        }
                        GeneratedField::TsEvent => {
                            if ts_event__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tsEvent"));
                            }
                            ts_event__ = map_.next_value()?;
                        }
                    }
                }
                Ok(StreamAggregatedPriceResponseV1 {
                    aggregate: aggregate__.unwrap_or_default(),
                    instrument_class: instrument_class__.unwrap_or_default(),
                    code: code__.unwrap_or_default(),
                    value: value__,
                    event_type: event_type__.unwrap_or_default(),
                    ts_event: ts_event__,
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamAggregatedPriceResponseV1", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for stream_aggregated_price_response_v1::EventType {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unknown => "UNKNOWN",
            Self::BestAsk => "BEST_ASK",
            Self::BestBid => "BEST_BID",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for stream_aggregated_price_response_v1::EventType {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "UNKNOWN",
            "BEST_ASK",
            "BEST_BID",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = stream_aggregated_price_response_v1::EventType;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(formatter, "expected one of: {:?}", &FIELDS)
            }

            fn visit_i64<E>(self, v: i64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Signed(v), &self)
                    })
            }

            fn visit_u64<E>(self, v: u64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Unsigned(v), &self)
                    })
            }

            fn visit_str<E>(self, value: &str) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                match value {
                    "UNKNOWN" => Ok(stream_aggregated_price_response_v1::EventType::Unknown),
                    "BEST_ASK" => Ok(stream_aggregated_price_response_v1::EventType::BestAsk),
                    "BEST_BID" => Ok(stream_aggregated_price_response_v1::EventType::BestBid),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for StreamAggregatedPriceValue {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.price.is_empty() {
            len += 1;
        }
        if !self.volume.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamAggregatedPriceValue", len)?;
        if !self.price.is_empty() {
            struct_ser.serialize_field("price", &self.price)?;
        }
        if !self.volume.is_empty() {
            struct_ser.serialize_field("volume", &self.volume)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamAggregatedPriceValue {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "price",
            "volume",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Price,
            Volume,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "price" => Ok(GeneratedField::Price),
                            "volume" => Ok(GeneratedField::Volume),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamAggregatedPriceValue;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamAggregatedPriceValue")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamAggregatedPriceValue, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut price__ = None;
                let mut volume__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Price => {
                            if price__.is_some() {
                                return Err(serde::de::Error::duplicate_field("price"));
                            }
                            price__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Volume => {
                            if volume__.is_some() {
                                return Err(serde::de::Error::duplicate_field("volume"));
                            }
                            volume__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(StreamAggregatedPriceValue {
                    price: price__.unwrap_or_default(),
                    volume: volume__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamAggregatedPriceValue", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamAggregatedQuoteRequestV2 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.instrument_class.is_empty() {
            len += 1;
        }
        if !self.code.is_empty() {
            len += 1;
        }
        if self.interval.is_some() {
            len += 1;
        }
        if self.include_unvetted_price {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamAggregatedQuoteRequestV2", len)?;
        if !self.instrument_class.is_empty() {
            struct_ser.serialize_field("instrumentClass", &self.instrument_class)?;
        }
        if !self.code.is_empty() {
            struct_ser.serialize_field("code", &self.code)?;
        }
        if let Some(v) = self.interval.as_ref() {
            struct_ser.serialize_field("interval", v)?;
        }
        if self.include_unvetted_price {
            struct_ser.serialize_field("includeUnvettedPrice", &self.include_unvetted_price)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamAggregatedQuoteRequestV2 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "instrument_class",
            "instrumentClass",
            "code",
            "interval",
            "include_unvetted_price",
            "includeUnvettedPrice",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            InstrumentClass,
            Code,
            Interval,
            IncludeUnvettedPrice,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "instrumentClass" | "instrument_class" => Ok(GeneratedField::InstrumentClass),
                            "code" => Ok(GeneratedField::Code),
                            "interval" => Ok(GeneratedField::Interval),
                            "includeUnvettedPrice" | "include_unvetted_price" => Ok(GeneratedField::IncludeUnvettedPrice),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamAggregatedQuoteRequestV2;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamAggregatedQuoteRequestV2")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamAggregatedQuoteRequestV2, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut instrument_class__ = None;
                let mut code__ = None;
                let mut interval__ = None;
                let mut include_unvetted_price__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::InstrumentClass => {
                            if instrument_class__.is_some() {
                                return Err(serde::de::Error::duplicate_field("instrumentClass"));
                            }
                            instrument_class__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Code => {
                            if code__.is_some() {
                                return Err(serde::de::Error::duplicate_field("code"));
                            }
                            code__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Interval => {
                            if interval__.is_some() {
                                return Err(serde::de::Error::duplicate_field("interval"));
                            }
                            interval__ = map_.next_value()?;
                        }
                        GeneratedField::IncludeUnvettedPrice => {
                            if include_unvetted_price__.is_some() {
                                return Err(serde::de::Error::duplicate_field("includeUnvettedPrice"));
                            }
                            include_unvetted_price__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(StreamAggregatedQuoteRequestV2 {
                    instrument_class: instrument_class__.unwrap_or_default(),
                    code: code__.unwrap_or_default(),
                    interval: interval__,
                    include_unvetted_price: include_unvetted_price__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamAggregatedQuoteRequestV2", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamAggregatedQuoteResponseV2 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.aggregate.is_empty() {
            len += 1;
        }
        if !self.instrument_class.is_empty() {
            len += 1;
        }
        if !self.code.is_empty() {
            len += 1;
        }
        if self.event_type != 0 {
            len += 1;
        }
        if self.ts_event.is_some() {
            len += 1;
        }
        if self.vetted.is_some() {
            len += 1;
        }
        if self.unvetted.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamAggregatedQuoteResponseV2", len)?;
        if !self.aggregate.is_empty() {
            struct_ser.serialize_field("aggregate", &self.aggregate)?;
        }
        if !self.instrument_class.is_empty() {
            struct_ser.serialize_field("instrumentClass", &self.instrument_class)?;
        }
        if !self.code.is_empty() {
            struct_ser.serialize_field("code", &self.code)?;
        }
        if self.event_type != 0 {
            let v = stream_aggregated_quote_response_v2::EventType::try_from(self.event_type)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.event_type)))?;
            struct_ser.serialize_field("eventType", &v)?;
        }
        if let Some(v) = self.ts_event.as_ref() {
            struct_ser.serialize_field("tsEvent", v)?;
        }
        if let Some(v) = self.vetted.as_ref() {
            struct_ser.serialize_field("vetted", v)?;
        }
        if let Some(v) = self.unvetted.as_ref() {
            struct_ser.serialize_field("unvetted", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamAggregatedQuoteResponseV2 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "aggregate",
            "instrument_class",
            "instrumentClass",
            "code",
            "event_type",
            "eventType",
            "ts_event",
            "tsEvent",
            "vetted",
            "unvetted",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Aggregate,
            InstrumentClass,
            Code,
            EventType,
            TsEvent,
            Vetted,
            Unvetted,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "aggregate" => Ok(GeneratedField::Aggregate),
                            "instrumentClass" | "instrument_class" => Ok(GeneratedField::InstrumentClass),
                            "code" => Ok(GeneratedField::Code),
                            "eventType" | "event_type" => Ok(GeneratedField::EventType),
                            "tsEvent" | "ts_event" => Ok(GeneratedField::TsEvent),
                            "vetted" => Ok(GeneratedField::Vetted),
                            "unvetted" => Ok(GeneratedField::Unvetted),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamAggregatedQuoteResponseV2;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamAggregatedQuoteResponseV2")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamAggregatedQuoteResponseV2, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut aggregate__ = None;
                let mut instrument_class__ = None;
                let mut code__ = None;
                let mut event_type__ = None;
                let mut ts_event__ = None;
                let mut vetted__ = None;
                let mut unvetted__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Aggregate => {
                            if aggregate__.is_some() {
                                return Err(serde::de::Error::duplicate_field("aggregate"));
                            }
                            aggregate__ = Some(map_.next_value()?);
                        }
                        GeneratedField::InstrumentClass => {
                            if instrument_class__.is_some() {
                                return Err(serde::de::Error::duplicate_field("instrumentClass"));
                            }
                            instrument_class__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Code => {
                            if code__.is_some() {
                                return Err(serde::de::Error::duplicate_field("code"));
                            }
                            code__ = Some(map_.next_value()?);
                        }
                        GeneratedField::EventType => {
                            if event_type__.is_some() {
                                return Err(serde::de::Error::duplicate_field("eventType"));
                            }
                            event_type__ = Some(map_.next_value::<stream_aggregated_quote_response_v2::EventType>()? as i32);
                        }
                        GeneratedField::TsEvent => {
                            if ts_event__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tsEvent"));
                            }
                            ts_event__ = map_.next_value()?;
                        }
                        GeneratedField::Vetted => {
                            if vetted__.is_some() {
                                return Err(serde::de::Error::duplicate_field("vetted"));
                            }
                            vetted__ = map_.next_value()?;
                        }
                        GeneratedField::Unvetted => {
                            if unvetted__.is_some() {
                                return Err(serde::de::Error::duplicate_field("unvetted"));
                            }
                            unvetted__ = map_.next_value()?;
                        }
                    }
                }
                Ok(StreamAggregatedQuoteResponseV2 {
                    aggregate: aggregate__.unwrap_or_default(),
                    instrument_class: instrument_class__.unwrap_or_default(),
                    code: code__.unwrap_or_default(),
                    event_type: event_type__.unwrap_or_default(),
                    ts_event: ts_event__,
                    vetted: vetted__,
                    unvetted: unvetted__,
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamAggregatedQuoteResponseV2", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for stream_aggregated_quote_response_v2::EventType {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unknown => "UNKNOWN",
            Self::BestAsk => "BEST_ASK",
            Self::BestBid => "BEST_BID",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for stream_aggregated_quote_response_v2::EventType {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "UNKNOWN",
            "BEST_ASK",
            "BEST_BID",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = stream_aggregated_quote_response_v2::EventType;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(formatter, "expected one of: {:?}", &FIELDS)
            }

            fn visit_i64<E>(self, v: i64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Signed(v), &self)
                    })
            }

            fn visit_u64<E>(self, v: u64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Unsigned(v), &self)
                    })
            }

            fn visit_str<E>(self, value: &str) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                match value {
                    "UNKNOWN" => Ok(stream_aggregated_quote_response_v2::EventType::Unknown),
                    "BEST_ASK" => Ok(stream_aggregated_quote_response_v2::EventType::BestAsk),
                    "BEST_BID" => Ok(stream_aggregated_quote_response_v2::EventType::BestBid),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for StreamAggregatedQuoteValue {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.price.is_empty() {
            len += 1;
        }
        if !self.volume.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamAggregatedQuoteValue", len)?;
        if !self.price.is_empty() {
            struct_ser.serialize_field("price", &self.price)?;
        }
        if !self.volume.is_empty() {
            struct_ser.serialize_field("volume", &self.volume)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamAggregatedQuoteValue {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "price",
            "volume",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Price,
            Volume,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "price" => Ok(GeneratedField::Price),
                            "volume" => Ok(GeneratedField::Volume),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamAggregatedQuoteValue;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamAggregatedQuoteValue")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamAggregatedQuoteValue, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut price__ = None;
                let mut volume__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Price => {
                            if price__.is_some() {
                                return Err(serde::de::Error::duplicate_field("price"));
                            }
                            price__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Volume => {
                            if volume__.is_some() {
                                return Err(serde::de::Error::duplicate_field("volume"));
                            }
                            volume__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(StreamAggregatedQuoteValue {
                    price: price__.unwrap_or_default(),
                    volume: volume__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamAggregatedQuoteValue", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamAggregatedStatePriceRequestV1 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.assets.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamAggregatedStatePriceRequestV1", len)?;
        if !self.assets.is_empty() {
            struct_ser.serialize_field("assets", &self.assets)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamAggregatedStatePriceRequestV1 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "assets",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Assets,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "assets" => Ok(GeneratedField::Assets),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamAggregatedStatePriceRequestV1;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamAggregatedStatePriceRequestV1")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamAggregatedStatePriceRequestV1, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut assets__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Assets => {
                            if assets__.is_some() {
                                return Err(serde::de::Error::duplicate_field("assets"));
                            }
                            assets__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(StreamAggregatedStatePriceRequestV1 {
                    assets: assets__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamAggregatedStatePriceRequestV1", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamAggregatedStatePriceResponseV1 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.datetime.is_some() {
            len += 1;
        }
        if !self.base.is_empty() {
            len += 1;
        }
        if !self.aggregated_price_usd.is_empty() {
            len += 1;
        }
        if !self.aggregated_price_lst.is_empty() {
            len += 1;
        }
        if self.ts_event.is_some() {
            len += 1;
        }
        if !self.lst_quote.is_empty() {
            len += 1;
        }
        if !self.aggregated_market_depth_m1_usd.is_empty() {
            len += 1;
        }
        if !self.aggregated_market_depth_p1_usd.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamAggregatedStatePriceResponseV1", len)?;
        if let Some(v) = self.datetime.as_ref() {
            struct_ser.serialize_field("datetime", v)?;
        }
        if !self.base.is_empty() {
            struct_ser.serialize_field("base", &self.base)?;
        }
        if !self.aggregated_price_usd.is_empty() {
            struct_ser.serialize_field("aggregatedPriceUsd", &self.aggregated_price_usd)?;
        }
        if !self.aggregated_price_lst.is_empty() {
            struct_ser.serialize_field("aggregatedPriceLst", &self.aggregated_price_lst)?;
        }
        if let Some(v) = self.ts_event.as_ref() {
            struct_ser.serialize_field("tsEvent", v)?;
        }
        if !self.lst_quote.is_empty() {
            struct_ser.serialize_field("lstQuote", &self.lst_quote)?;
        }
        if !self.aggregated_market_depth_m1_usd.is_empty() {
            struct_ser.serialize_field("aggregatedMarketDepthM1Usd", &self.aggregated_market_depth_m1_usd)?;
        }
        if !self.aggregated_market_depth_p1_usd.is_empty() {
            struct_ser.serialize_field("aggregatedMarketDepthP1Usd", &self.aggregated_market_depth_p1_usd)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamAggregatedStatePriceResponseV1 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "datetime",
            "base",
            "aggregated_price_usd",
            "aggregatedPriceUsd",
            "aggregated_price_lst",
            "aggregatedPriceLst",
            "ts_event",
            "tsEvent",
            "lst_quote",
            "lstQuote",
            "aggregated_market_depth_m1_usd",
            "aggregatedMarketDepthM1Usd",
            "aggregated_market_depth_p1_usd",
            "aggregatedMarketDepthP1Usd",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Datetime,
            Base,
            AggregatedPriceUsd,
            AggregatedPriceLst,
            TsEvent,
            LstQuote,
            AggregatedMarketDepthM1Usd,
            AggregatedMarketDepthP1Usd,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "datetime" => Ok(GeneratedField::Datetime),
                            "base" => Ok(GeneratedField::Base),
                            "aggregatedPriceUsd" | "aggregated_price_usd" => Ok(GeneratedField::AggregatedPriceUsd),
                            "aggregatedPriceLst" | "aggregated_price_lst" => Ok(GeneratedField::AggregatedPriceLst),
                            "tsEvent" | "ts_event" => Ok(GeneratedField::TsEvent),
                            "lstQuote" | "lst_quote" => Ok(GeneratedField::LstQuote),
                            "aggregatedMarketDepthM1Usd" | "aggregated_market_depth_m1_usd" => Ok(GeneratedField::AggregatedMarketDepthM1Usd),
                            "aggregatedMarketDepthP1Usd" | "aggregated_market_depth_p1_usd" => Ok(GeneratedField::AggregatedMarketDepthP1Usd),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamAggregatedStatePriceResponseV1;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamAggregatedStatePriceResponseV1")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamAggregatedStatePriceResponseV1, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut datetime__ = None;
                let mut base__ = None;
                let mut aggregated_price_usd__ = None;
                let mut aggregated_price_lst__ = None;
                let mut ts_event__ = None;
                let mut lst_quote__ = None;
                let mut aggregated_market_depth_m1_usd__ = None;
                let mut aggregated_market_depth_p1_usd__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Datetime => {
                            if datetime__.is_some() {
                                return Err(serde::de::Error::duplicate_field("datetime"));
                            }
                            datetime__ = map_.next_value()?;
                        }
                        GeneratedField::Base => {
                            if base__.is_some() {
                                return Err(serde::de::Error::duplicate_field("base"));
                            }
                            base__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AggregatedPriceUsd => {
                            if aggregated_price_usd__.is_some() {
                                return Err(serde::de::Error::duplicate_field("aggregatedPriceUsd"));
                            }
                            aggregated_price_usd__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AggregatedPriceLst => {
                            if aggregated_price_lst__.is_some() {
                                return Err(serde::de::Error::duplicate_field("aggregatedPriceLst"));
                            }
                            aggregated_price_lst__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TsEvent => {
                            if ts_event__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tsEvent"));
                            }
                            ts_event__ = map_.next_value()?;
                        }
                        GeneratedField::LstQuote => {
                            if lst_quote__.is_some() {
                                return Err(serde::de::Error::duplicate_field("lstQuote"));
                            }
                            lst_quote__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AggregatedMarketDepthM1Usd => {
                            if aggregated_market_depth_m1_usd__.is_some() {
                                return Err(serde::de::Error::duplicate_field("aggregatedMarketDepthM1Usd"));
                            }
                            aggregated_market_depth_m1_usd__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AggregatedMarketDepthP1Usd => {
                            if aggregated_market_depth_p1_usd__.is_some() {
                                return Err(serde::de::Error::duplicate_field("aggregatedMarketDepthP1Usd"));
                            }
                            aggregated_market_depth_p1_usd__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(StreamAggregatedStatePriceResponseV1 {
                    datetime: datetime__,
                    base: base__.unwrap_or_default(),
                    aggregated_price_usd: aggregated_price_usd__.unwrap_or_default(),
                    aggregated_price_lst: aggregated_price_lst__.unwrap_or_default(),
                    ts_event: ts_event__,
                    lst_quote: lst_quote__.unwrap_or_default(),
                    aggregated_market_depth_m1_usd: aggregated_market_depth_m1_usd__.unwrap_or_default(),
                    aggregated_market_depth_p1_usd: aggregated_market_depth_p1_usd__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamAggregatedStatePriceResponseV1", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamAggregatesDirectExchangeRateV2RequestV1 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.assets.is_some() {
            len += 1;
        }
        if self.window.is_some() {
            len += 1;
        }
        if !self.include_exchanges.is_empty() {
            len += 1;
        }
        if !self.exclude_exchanges.is_empty() {
            len += 1;
        }
        if self.update_frequency.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamAggregatesDirectExchangeRateV2RequestV1", len)?;
        if let Some(v) = self.assets.as_ref() {
            struct_ser.serialize_field("assets", v)?;
        }
        if let Some(v) = self.window.as_ref() {
            struct_ser.serialize_field("window", v)?;
        }
        if !self.include_exchanges.is_empty() {
            struct_ser.serialize_field("includeExchanges", &self.include_exchanges)?;
        }
        if !self.exclude_exchanges.is_empty() {
            struct_ser.serialize_field("excludeExchanges", &self.exclude_exchanges)?;
        }
        if let Some(v) = self.update_frequency.as_ref() {
            struct_ser.serialize_field("updateFrequency", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamAggregatesDirectExchangeRateV2RequestV1 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "assets",
            "window",
            "include_exchanges",
            "includeExchanges",
            "exclude_exchanges",
            "excludeExchanges",
            "update_frequency",
            "updateFrequency",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Assets,
            Window,
            IncludeExchanges,
            ExcludeExchanges,
            UpdateFrequency,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "assets" => Ok(GeneratedField::Assets),
                            "window" => Ok(GeneratedField::Window),
                            "includeExchanges" | "include_exchanges" => Ok(GeneratedField::IncludeExchanges),
                            "excludeExchanges" | "exclude_exchanges" => Ok(GeneratedField::ExcludeExchanges),
                            "updateFrequency" | "update_frequency" => Ok(GeneratedField::UpdateFrequency),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamAggregatesDirectExchangeRateV2RequestV1;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamAggregatesDirectExchangeRateV2RequestV1")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamAggregatesDirectExchangeRateV2RequestV1, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut assets__ = None;
                let mut window__ = None;
                let mut include_exchanges__ = None;
                let mut exclude_exchanges__ = None;
                let mut update_frequency__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Assets => {
                            if assets__.is_some() {
                                return Err(serde::de::Error::duplicate_field("assets"));
                            }
                            assets__ = map_.next_value()?;
                        }
                        GeneratedField::Window => {
                            if window__.is_some() {
                                return Err(serde::de::Error::duplicate_field("window"));
                            }
                            window__ = map_.next_value()?;
                        }
                        GeneratedField::IncludeExchanges => {
                            if include_exchanges__.is_some() {
                                return Err(serde::de::Error::duplicate_field("includeExchanges"));
                            }
                            include_exchanges__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ExcludeExchanges => {
                            if exclude_exchanges__.is_some() {
                                return Err(serde::de::Error::duplicate_field("excludeExchanges"));
                            }
                            exclude_exchanges__ = Some(map_.next_value()?);
                        }
                        GeneratedField::UpdateFrequency => {
                            if update_frequency__.is_some() {
                                return Err(serde::de::Error::duplicate_field("updateFrequency"));
                            }
                            update_frequency__ = map_.next_value()?;
                        }
                    }
                }
                Ok(StreamAggregatesDirectExchangeRateV2RequestV1 {
                    assets: assets__,
                    window: window__,
                    include_exchanges: include_exchanges__.unwrap_or_default(),
                    exclude_exchanges: exclude_exchanges__.unwrap_or_default(),
                    update_frequency: update_frequency__,
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamAggregatesDirectExchangeRateV2RequestV1", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamAggregatesDirectExchangeRateV2ResponseV1 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.assets.is_some() {
            len += 1;
        }
        if self.price != 0. {
            len += 1;
        }
        if self.timestamp.is_some() {
            len += 1;
        }
        if self.window.is_some() {
            len += 1;
        }
        if self.no_trade {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamAggregatesDirectExchangeRateV2ResponseV1", len)?;
        if let Some(v) = self.assets.as_ref() {
            struct_ser.serialize_field("assets", v)?;
        }
        if self.price != 0. {
            struct_ser.serialize_field("price", &self.price)?;
        }
        if let Some(v) = self.timestamp.as_ref() {
            struct_ser.serialize_field("timestamp", v)?;
        }
        if let Some(v) = self.window.as_ref() {
            struct_ser.serialize_field("window", v)?;
        }
        if self.no_trade {
            struct_ser.serialize_field("noTrade", &self.no_trade)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamAggregatesDirectExchangeRateV2ResponseV1 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "assets",
            "price",
            "timestamp",
            "window",
            "no_trade",
            "noTrade",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Assets,
            Price,
            Timestamp,
            Window,
            NoTrade,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "assets" => Ok(GeneratedField::Assets),
                            "price" => Ok(GeneratedField::Price),
                            "timestamp" => Ok(GeneratedField::Timestamp),
                            "window" => Ok(GeneratedField::Window),
                            "noTrade" | "no_trade" => Ok(GeneratedField::NoTrade),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamAggregatesDirectExchangeRateV2ResponseV1;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamAggregatesDirectExchangeRateV2ResponseV1")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamAggregatesDirectExchangeRateV2ResponseV1, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut assets__ = None;
                let mut price__ = None;
                let mut timestamp__ = None;
                let mut window__ = None;
                let mut no_trade__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Assets => {
                            if assets__.is_some() {
                                return Err(serde::de::Error::duplicate_field("assets"));
                            }
                            assets__ = map_.next_value()?;
                        }
                        GeneratedField::Price => {
                            if price__.is_some() {
                                return Err(serde::de::Error::duplicate_field("price"));
                            }
                            price__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Timestamp => {
                            if timestamp__.is_some() {
                                return Err(serde::de::Error::duplicate_field("timestamp"));
                            }
                            timestamp__ = map_.next_value()?;
                        }
                        GeneratedField::Window => {
                            if window__.is_some() {
                                return Err(serde::de::Error::duplicate_field("window"));
                            }
                            window__ = map_.next_value()?;
                        }
                        GeneratedField::NoTrade => {
                            if no_trade__.is_some() {
                                return Err(serde::de::Error::duplicate_field("noTrade"));
                            }
                            no_trade__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(StreamAggregatesDirectExchangeRateV2ResponseV1 {
                    assets: assets__,
                    price: price__.unwrap_or_default(),
                    timestamp: timestamp__,
                    window: window__,
                    no_trade: no_trade__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamAggregatesDirectExchangeRateV2ResponseV1", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamAggregatesOhlcvRequestV1 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.instrument_criteria.is_some() {
            len += 1;
        }
        if !self.aggregate.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamAggregatesOHLCVRequestV1", len)?;
        if let Some(v) = self.instrument_criteria.as_ref() {
            struct_ser.serialize_field("instrumentCriteria", v)?;
        }
        if !self.aggregate.is_empty() {
            struct_ser.serialize_field("aggregate", &self.aggregate)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamAggregatesOhlcvRequestV1 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "instrument_criteria",
            "instrumentCriteria",
            "aggregate",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            InstrumentCriteria,
            Aggregate,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "instrumentCriteria" | "instrument_criteria" => Ok(GeneratedField::InstrumentCriteria),
                            "aggregate" => Ok(GeneratedField::Aggregate),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamAggregatesOhlcvRequestV1;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamAggregatesOHLCVRequestV1")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamAggregatesOhlcvRequestV1, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut instrument_criteria__ = None;
                let mut aggregate__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::InstrumentCriteria => {
                            if instrument_criteria__.is_some() {
                                return Err(serde::de::Error::duplicate_field("instrumentCriteria"));
                            }
                            instrument_criteria__ = map_.next_value()?;
                        }
                        GeneratedField::Aggregate => {
                            if aggregate__.is_some() {
                                return Err(serde::de::Error::duplicate_field("aggregate"));
                            }
                            aggregate__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(StreamAggregatesOhlcvRequestV1 {
                    instrument_criteria: instrument_criteria__,
                    aggregate: aggregate__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamAggregatesOHLCVRequestV1", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamAggregatesOhlcvResponseV1 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.aggregate.is_empty() {
            len += 1;
        }
        if !self.class.is_empty() {
            len += 1;
        }
        if !self.close.is_empty() {
            len += 1;
        }
        if !self.exchange.is_empty() {
            len += 1;
        }
        if !self.high.is_empty() {
            len += 1;
        }
        if !self.low.is_empty() {
            len += 1;
        }
        if !self.open.is_empty() {
            len += 1;
        }
        if !self.sequence_id.is_empty() {
            len += 1;
        }
        if !self.code.is_empty() {
            len += 1;
        }
        if self.timestamp.is_some() {
            len += 1;
        }
        if !self.uid.is_empty() {
            len += 1;
        }
        if !self.volume.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamAggregatesOHLCVResponseV1", len)?;
        if !self.aggregate.is_empty() {
            struct_ser.serialize_field("aggregate", &self.aggregate)?;
        }
        if !self.class.is_empty() {
            struct_ser.serialize_field("class", &self.class)?;
        }
        if !self.close.is_empty() {
            struct_ser.serialize_field("close", &self.close)?;
        }
        if !self.exchange.is_empty() {
            struct_ser.serialize_field("exchange", &self.exchange)?;
        }
        if !self.high.is_empty() {
            struct_ser.serialize_field("high", &self.high)?;
        }
        if !self.low.is_empty() {
            struct_ser.serialize_field("low", &self.low)?;
        }
        if !self.open.is_empty() {
            struct_ser.serialize_field("open", &self.open)?;
        }
        if !self.sequence_id.is_empty() {
            struct_ser.serialize_field("sequenceId", &self.sequence_id)?;
        }
        if !self.code.is_empty() {
            struct_ser.serialize_field("code", &self.code)?;
        }
        if let Some(v) = self.timestamp.as_ref() {
            struct_ser.serialize_field("timestamp", v)?;
        }
        if !self.uid.is_empty() {
            struct_ser.serialize_field("uid", &self.uid)?;
        }
        if !self.volume.is_empty() {
            struct_ser.serialize_field("volume", &self.volume)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamAggregatesOhlcvResponseV1 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "aggregate",
            "class",
            "close",
            "exchange",
            "high",
            "low",
            "open",
            "sequence_id",
            "sequenceId",
            "code",
            "timestamp",
            "uid",
            "volume",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Aggregate,
            Class,
            Close,
            Exchange,
            High,
            Low,
            Open,
            SequenceId,
            Code,
            Timestamp,
            Uid,
            Volume,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "aggregate" => Ok(GeneratedField::Aggregate),
                            "class" => Ok(GeneratedField::Class),
                            "close" => Ok(GeneratedField::Close),
                            "exchange" => Ok(GeneratedField::Exchange),
                            "high" => Ok(GeneratedField::High),
                            "low" => Ok(GeneratedField::Low),
                            "open" => Ok(GeneratedField::Open),
                            "sequenceId" | "sequence_id" => Ok(GeneratedField::SequenceId),
                            "code" => Ok(GeneratedField::Code),
                            "timestamp" => Ok(GeneratedField::Timestamp),
                            "uid" => Ok(GeneratedField::Uid),
                            "volume" => Ok(GeneratedField::Volume),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamAggregatesOhlcvResponseV1;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamAggregatesOHLCVResponseV1")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamAggregatesOhlcvResponseV1, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut aggregate__ = None;
                let mut class__ = None;
                let mut close__ = None;
                let mut exchange__ = None;
                let mut high__ = None;
                let mut low__ = None;
                let mut open__ = None;
                let mut sequence_id__ = None;
                let mut code__ = None;
                let mut timestamp__ = None;
                let mut uid__ = None;
                let mut volume__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Aggregate => {
                            if aggregate__.is_some() {
                                return Err(serde::de::Error::duplicate_field("aggregate"));
                            }
                            aggregate__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Class => {
                            if class__.is_some() {
                                return Err(serde::de::Error::duplicate_field("class"));
                            }
                            class__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Close => {
                            if close__.is_some() {
                                return Err(serde::de::Error::duplicate_field("close"));
                            }
                            close__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Exchange => {
                            if exchange__.is_some() {
                                return Err(serde::de::Error::duplicate_field("exchange"));
                            }
                            exchange__ = Some(map_.next_value()?);
                        }
                        GeneratedField::High => {
                            if high__.is_some() {
                                return Err(serde::de::Error::duplicate_field("high"));
                            }
                            high__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Low => {
                            if low__.is_some() {
                                return Err(serde::de::Error::duplicate_field("low"));
                            }
                            low__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Open => {
                            if open__.is_some() {
                                return Err(serde::de::Error::duplicate_field("open"));
                            }
                            open__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SequenceId => {
                            if sequence_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sequenceId"));
                            }
                            sequence_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Code => {
                            if code__.is_some() {
                                return Err(serde::de::Error::duplicate_field("code"));
                            }
                            code__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Timestamp => {
                            if timestamp__.is_some() {
                                return Err(serde::de::Error::duplicate_field("timestamp"));
                            }
                            timestamp__ = map_.next_value()?;
                        }
                        GeneratedField::Uid => {
                            if uid__.is_some() {
                                return Err(serde::de::Error::duplicate_field("uid"));
                            }
                            uid__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Volume => {
                            if volume__.is_some() {
                                return Err(serde::de::Error::duplicate_field("volume"));
                            }
                            volume__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(StreamAggregatesOhlcvResponseV1 {
                    aggregate: aggregate__.unwrap_or_default(),
                    class: class__.unwrap_or_default(),
                    close: close__.unwrap_or_default(),
                    exchange: exchange__.unwrap_or_default(),
                    high: high__.unwrap_or_default(),
                    low: low__.unwrap_or_default(),
                    open: open__.unwrap_or_default(),
                    sequence_id: sequence_id__.unwrap_or_default(),
                    code: code__.unwrap_or_default(),
                    timestamp: timestamp__,
                    uid: uid__.unwrap_or_default(),
                    volume: volume__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamAggregatesOHLCVResponseV1", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamAggregatesSpotExchangeRateV2RequestV1 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.assets.is_some() {
            len += 1;
        }
        if self.window.is_some() {
            len += 1;
        }
        if !self.include_exchanges.is_empty() {
            len += 1;
        }
        if !self.exclude_exchanges.is_empty() {
            len += 1;
        }
        if self.update_frequency.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamAggregatesSpotExchangeRateV2RequestV1", len)?;
        if let Some(v) = self.assets.as_ref() {
            struct_ser.serialize_field("assets", v)?;
        }
        if let Some(v) = self.window.as_ref() {
            struct_ser.serialize_field("window", v)?;
        }
        if !self.include_exchanges.is_empty() {
            struct_ser.serialize_field("includeExchanges", &self.include_exchanges)?;
        }
        if !self.exclude_exchanges.is_empty() {
            struct_ser.serialize_field("excludeExchanges", &self.exclude_exchanges)?;
        }
        if let Some(v) = self.update_frequency.as_ref() {
            struct_ser.serialize_field("updateFrequency", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamAggregatesSpotExchangeRateV2RequestV1 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "assets",
            "window",
            "include_exchanges",
            "includeExchanges",
            "exclude_exchanges",
            "excludeExchanges",
            "update_frequency",
            "updateFrequency",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Assets,
            Window,
            IncludeExchanges,
            ExcludeExchanges,
            UpdateFrequency,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "assets" => Ok(GeneratedField::Assets),
                            "window" => Ok(GeneratedField::Window),
                            "includeExchanges" | "include_exchanges" => Ok(GeneratedField::IncludeExchanges),
                            "excludeExchanges" | "exclude_exchanges" => Ok(GeneratedField::ExcludeExchanges),
                            "updateFrequency" | "update_frequency" => Ok(GeneratedField::UpdateFrequency),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamAggregatesSpotExchangeRateV2RequestV1;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamAggregatesSpotExchangeRateV2RequestV1")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamAggregatesSpotExchangeRateV2RequestV1, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut assets__ = None;
                let mut window__ = None;
                let mut include_exchanges__ = None;
                let mut exclude_exchanges__ = None;
                let mut update_frequency__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Assets => {
                            if assets__.is_some() {
                                return Err(serde::de::Error::duplicate_field("assets"));
                            }
                            assets__ = map_.next_value()?;
                        }
                        GeneratedField::Window => {
                            if window__.is_some() {
                                return Err(serde::de::Error::duplicate_field("window"));
                            }
                            window__ = map_.next_value()?;
                        }
                        GeneratedField::IncludeExchanges => {
                            if include_exchanges__.is_some() {
                                return Err(serde::de::Error::duplicate_field("includeExchanges"));
                            }
                            include_exchanges__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ExcludeExchanges => {
                            if exclude_exchanges__.is_some() {
                                return Err(serde::de::Error::duplicate_field("excludeExchanges"));
                            }
                            exclude_exchanges__ = Some(map_.next_value()?);
                        }
                        GeneratedField::UpdateFrequency => {
                            if update_frequency__.is_some() {
                                return Err(serde::de::Error::duplicate_field("updateFrequency"));
                            }
                            update_frequency__ = map_.next_value()?;
                        }
                    }
                }
                Ok(StreamAggregatesSpotExchangeRateV2RequestV1 {
                    assets: assets__,
                    window: window__,
                    include_exchanges: include_exchanges__.unwrap_or_default(),
                    exclude_exchanges: exclude_exchanges__.unwrap_or_default(),
                    update_frequency: update_frequency__,
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamAggregatesSpotExchangeRateV2RequestV1", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamAggregatesSpotExchangeRateV2ResponseV1 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.assets.is_some() {
            len += 1;
        }
        if self.price != 0. {
            len += 1;
        }
        if self.timestamp.is_some() {
            len += 1;
        }
        if self.window.is_some() {
            len += 1;
        }
        if self.no_trade {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamAggregatesSpotExchangeRateV2ResponseV1", len)?;
        if let Some(v) = self.assets.as_ref() {
            struct_ser.serialize_field("assets", v)?;
        }
        if self.price != 0. {
            struct_ser.serialize_field("price", &self.price)?;
        }
        if let Some(v) = self.timestamp.as_ref() {
            struct_ser.serialize_field("timestamp", v)?;
        }
        if let Some(v) = self.window.as_ref() {
            struct_ser.serialize_field("window", v)?;
        }
        if self.no_trade {
            struct_ser.serialize_field("noTrade", &self.no_trade)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamAggregatesSpotExchangeRateV2ResponseV1 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "assets",
            "price",
            "timestamp",
            "window",
            "no_trade",
            "noTrade",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Assets,
            Price,
            Timestamp,
            Window,
            NoTrade,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "assets" => Ok(GeneratedField::Assets),
                            "price" => Ok(GeneratedField::Price),
                            "timestamp" => Ok(GeneratedField::Timestamp),
                            "window" => Ok(GeneratedField::Window),
                            "noTrade" | "no_trade" => Ok(GeneratedField::NoTrade),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamAggregatesSpotExchangeRateV2ResponseV1;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamAggregatesSpotExchangeRateV2ResponseV1")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamAggregatesSpotExchangeRateV2ResponseV1, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut assets__ = None;
                let mut price__ = None;
                let mut timestamp__ = None;
                let mut window__ = None;
                let mut no_trade__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Assets => {
                            if assets__.is_some() {
                                return Err(serde::de::Error::duplicate_field("assets"));
                            }
                            assets__ = map_.next_value()?;
                        }
                        GeneratedField::Price => {
                            if price__.is_some() {
                                return Err(serde::de::Error::duplicate_field("price"));
                            }
                            price__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Timestamp => {
                            if timestamp__.is_some() {
                                return Err(serde::de::Error::duplicate_field("timestamp"));
                            }
                            timestamp__ = map_.next_value()?;
                        }
                        GeneratedField::Window => {
                            if window__.is_some() {
                                return Err(serde::de::Error::duplicate_field("window"));
                            }
                            window__ = map_.next_value()?;
                        }
                        GeneratedField::NoTrade => {
                            if no_trade__.is_some() {
                                return Err(serde::de::Error::duplicate_field("noTrade"));
                            }
                            no_trade__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(StreamAggregatesSpotExchangeRateV2ResponseV1 {
                    assets: assets__,
                    price: price__.unwrap_or_default(),
                    timestamp: timestamp__,
                    window: window__,
                    no_trade: no_trade__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamAggregatesSpotExchangeRateV2ResponseV1", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamAggregatesVwapRequestV1 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.instrument_criteria.is_some() {
            len += 1;
        }
        if !self.aggregate.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamAggregatesVWAPRequestV1", len)?;
        if let Some(v) = self.instrument_criteria.as_ref() {
            struct_ser.serialize_field("instrumentCriteria", v)?;
        }
        if !self.aggregate.is_empty() {
            struct_ser.serialize_field("aggregate", &self.aggregate)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamAggregatesVwapRequestV1 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "instrument_criteria",
            "instrumentCriteria",
            "aggregate",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            InstrumentCriteria,
            Aggregate,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "instrumentCriteria" | "instrument_criteria" => Ok(GeneratedField::InstrumentCriteria),
                            "aggregate" => Ok(GeneratedField::Aggregate),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamAggregatesVwapRequestV1;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamAggregatesVWAPRequestV1")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamAggregatesVwapRequestV1, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut instrument_criteria__ = None;
                let mut aggregate__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::InstrumentCriteria => {
                            if instrument_criteria__.is_some() {
                                return Err(serde::de::Error::duplicate_field("instrumentCriteria"));
                            }
                            instrument_criteria__ = map_.next_value()?;
                        }
                        GeneratedField::Aggregate => {
                            if aggregate__.is_some() {
                                return Err(serde::de::Error::duplicate_field("aggregate"));
                            }
                            aggregate__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(StreamAggregatesVwapRequestV1 {
                    instrument_criteria: instrument_criteria__,
                    aggregate: aggregate__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamAggregatesVWAPRequestV1", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamAggregatesVwapResponseV1 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.aggregate.is_empty() {
            len += 1;
        }
        if !self.class.is_empty() {
            len += 1;
        }
        if !self.code.is_empty() {
            len += 1;
        }
        if !self.exchange.is_empty() {
            len += 1;
        }
        if !self.sequence_id.is_empty() {
            len += 1;
        }
        if self.price != 0. {
            len += 1;
        }
        if self.ts_event.is_some() {
            len += 1;
        }
        if !self.uid.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamAggregatesVWAPResponseV1", len)?;
        if !self.aggregate.is_empty() {
            struct_ser.serialize_field("aggregate", &self.aggregate)?;
        }
        if !self.class.is_empty() {
            struct_ser.serialize_field("class", &self.class)?;
        }
        if !self.code.is_empty() {
            struct_ser.serialize_field("code", &self.code)?;
        }
        if !self.exchange.is_empty() {
            struct_ser.serialize_field("exchange", &self.exchange)?;
        }
        if !self.sequence_id.is_empty() {
            struct_ser.serialize_field("sequenceId", &self.sequence_id)?;
        }
        if self.price != 0. {
            struct_ser.serialize_field("price", &self.price)?;
        }
        if let Some(v) = self.ts_event.as_ref() {
            struct_ser.serialize_field("tsEvent", v)?;
        }
        if !self.uid.is_empty() {
            struct_ser.serialize_field("uid", &self.uid)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamAggregatesVwapResponseV1 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "aggregate",
            "class",
            "code",
            "exchange",
            "sequence_id",
            "sequenceId",
            "price",
            "ts_event",
            "tsEvent",
            "uid",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Aggregate,
            Class,
            Code,
            Exchange,
            SequenceId,
            Price,
            TsEvent,
            Uid,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "aggregate" => Ok(GeneratedField::Aggregate),
                            "class" => Ok(GeneratedField::Class),
                            "code" => Ok(GeneratedField::Code),
                            "exchange" => Ok(GeneratedField::Exchange),
                            "sequenceId" | "sequence_id" => Ok(GeneratedField::SequenceId),
                            "price" => Ok(GeneratedField::Price),
                            "tsEvent" | "ts_event" => Ok(GeneratedField::TsEvent),
                            "uid" => Ok(GeneratedField::Uid),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamAggregatesVwapResponseV1;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamAggregatesVWAPResponseV1")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamAggregatesVwapResponseV1, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut aggregate__ = None;
                let mut class__ = None;
                let mut code__ = None;
                let mut exchange__ = None;
                let mut sequence_id__ = None;
                let mut price__ = None;
                let mut ts_event__ = None;
                let mut uid__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Aggregate => {
                            if aggregate__.is_some() {
                                return Err(serde::de::Error::duplicate_field("aggregate"));
                            }
                            aggregate__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Class => {
                            if class__.is_some() {
                                return Err(serde::de::Error::duplicate_field("class"));
                            }
                            class__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Code => {
                            if code__.is_some() {
                                return Err(serde::de::Error::duplicate_field("code"));
                            }
                            code__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Exchange => {
                            if exchange__.is_some() {
                                return Err(serde::de::Error::duplicate_field("exchange"));
                            }
                            exchange__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SequenceId => {
                            if sequence_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sequenceId"));
                            }
                            sequence_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Price => {
                            if price__.is_some() {
                                return Err(serde::de::Error::duplicate_field("price"));
                            }
                            price__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::TsEvent => {
                            if ts_event__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tsEvent"));
                            }
                            ts_event__ = map_.next_value()?;
                        }
                        GeneratedField::Uid => {
                            if uid__.is_some() {
                                return Err(serde::de::Error::duplicate_field("uid"));
                            }
                            uid__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(StreamAggregatesVwapResponseV1 {
                    aggregate: aggregate__.unwrap_or_default(),
                    class: class__.unwrap_or_default(),
                    code: code__.unwrap_or_default(),
                    exchange: exchange__.unwrap_or_default(),
                    sequence_id: sequence_id__.unwrap_or_default(),
                    price: price__.unwrap_or_default(),
                    ts_event: ts_event__,
                    uid: uid__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamAggregatesVWAPResponseV1", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamCantonOracleServiceRequestV2 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.feeds.is_empty() {
            len += 1;
        }
        if !self.network.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamCantonOracleServiceRequestV2", len)?;
        if !self.feeds.is_empty() {
            struct_ser.serialize_field("feeds", &self.feeds)?;
        }
        if !self.network.is_empty() {
            struct_ser.serialize_field("network", &self.network)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamCantonOracleServiceRequestV2 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "feeds",
            "network",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Feeds,
            Network,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "feeds" => Ok(GeneratedField::Feeds),
                            "network" => Ok(GeneratedField::Network),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamCantonOracleServiceRequestV2;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamCantonOracleServiceRequestV2")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamCantonOracleServiceRequestV2, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut feeds__ = None;
                let mut network__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Feeds => {
                            if feeds__.is_some() {
                                return Err(serde::de::Error::duplicate_field("feeds"));
                            }
                            feeds__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Network => {
                            if network__.is_some() {
                                return Err(serde::de::Error::duplicate_field("network"));
                            }
                            network__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(StreamCantonOracleServiceRequestV2 {
                    feeds: feeds__.unwrap_or_default(),
                    network: network__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamCantonOracleServiceRequestV2", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamCantonOracleServiceResponseV2 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.network.is_empty() {
            len += 1;
        }
        if !self.feed_category.is_empty() {
            len += 1;
        }
        if !self.feed_id.is_empty() {
            len += 1;
        }
        if self.payload.is_some() {
            len += 1;
        }
        if !self.signature.is_empty() {
            len += 1;
        }
        if !self.canonical_hash.is_empty() {
            len += 1;
        }
        if self.verifier_contract.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamCantonOracleServiceResponseV2", len)?;
        if !self.network.is_empty() {
            struct_ser.serialize_field("network", &self.network)?;
        }
        if !self.feed_category.is_empty() {
            struct_ser.serialize_field("feedCategory", &self.feed_category)?;
        }
        if !self.feed_id.is_empty() {
            struct_ser.serialize_field("feedId", &self.feed_id)?;
        }
        if let Some(v) = self.payload.as_ref() {
            struct_ser.serialize_field("payload", v)?;
        }
        if !self.signature.is_empty() {
            struct_ser.serialize_field("signature", &self.signature)?;
        }
        if !self.canonical_hash.is_empty() {
            struct_ser.serialize_field("canonicalHash", &self.canonical_hash)?;
        }
        if let Some(v) = self.verifier_contract.as_ref() {
            struct_ser.serialize_field("verifierContract", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamCantonOracleServiceResponseV2 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "network",
            "feed_category",
            "feedCategory",
            "feed_id",
            "feedId",
            "payload",
            "signature",
            "canonical_hash",
            "canonicalHash",
            "verifier_contract",
            "verifierContract",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Network,
            FeedCategory,
            FeedId,
            Payload,
            Signature,
            CanonicalHash,
            VerifierContract,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "network" => Ok(GeneratedField::Network),
                            "feedCategory" | "feed_category" => Ok(GeneratedField::FeedCategory),
                            "feedId" | "feed_id" => Ok(GeneratedField::FeedId),
                            "payload" => Ok(GeneratedField::Payload),
                            "signature" => Ok(GeneratedField::Signature),
                            "canonicalHash" | "canonical_hash" => Ok(GeneratedField::CanonicalHash),
                            "verifierContract" | "verifier_contract" => Ok(GeneratedField::VerifierContract),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamCantonOracleServiceResponseV2;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamCantonOracleServiceResponseV2")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamCantonOracleServiceResponseV2, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut network__ = None;
                let mut feed_category__ = None;
                let mut feed_id__ = None;
                let mut payload__ = None;
                let mut signature__ = None;
                let mut canonical_hash__ = None;
                let mut verifier_contract__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Network => {
                            if network__.is_some() {
                                return Err(serde::de::Error::duplicate_field("network"));
                            }
                            network__ = Some(map_.next_value()?);
                        }
                        GeneratedField::FeedCategory => {
                            if feed_category__.is_some() {
                                return Err(serde::de::Error::duplicate_field("feedCategory"));
                            }
                            feed_category__ = Some(map_.next_value()?);
                        }
                        GeneratedField::FeedId => {
                            if feed_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("feedId"));
                            }
                            feed_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Payload => {
                            if payload__.is_some() {
                                return Err(serde::de::Error::duplicate_field("payload"));
                            }
                            payload__ = map_.next_value()?;
                        }
                        GeneratedField::Signature => {
                            if signature__.is_some() {
                                return Err(serde::de::Error::duplicate_field("signature"));
                            }
                            signature__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CanonicalHash => {
                            if canonical_hash__.is_some() {
                                return Err(serde::de::Error::duplicate_field("canonicalHash"));
                            }
                            canonical_hash__ = Some(map_.next_value()?);
                        }
                        GeneratedField::VerifierContract => {
                            if verifier_contract__.is_some() {
                                return Err(serde::de::Error::duplicate_field("verifierContract"));
                            }
                            verifier_contract__ = map_.next_value()?;
                        }
                    }
                }
                Ok(StreamCantonOracleServiceResponseV2 {
                    network: network__.unwrap_or_default(),
                    feed_category: feed_category__.unwrap_or_default(),
                    feed_id: feed_id__.unwrap_or_default(),
                    payload: payload__,
                    signature: signature__.unwrap_or_default(),
                    canonical_hash: canonical_hash__.unwrap_or_default(),
                    verifier_contract: verifier_contract__,
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamCantonOracleServiceResponseV2", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamCompositeIndicesServiceRequestV1 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.index_code.is_empty() {
            len += 1;
        }
        if !self.commodities.is_empty() {
            len += 1;
        }
        if self.interval.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamCompositeIndicesServiceRequestV1", len)?;
        if !self.index_code.is_empty() {
            struct_ser.serialize_field("indexCode", &self.index_code)?;
        }
        if !self.commodities.is_empty() {
            let v = self.commodities.iter().cloned().map(|v| {
                StreamIndexCommodity::try_from(v)
                    .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", v)))
                }).collect::<std::result::Result<Vec<_>, _>>()?;
            struct_ser.serialize_field("commodities", &v)?;
        }
        if let Some(v) = self.interval.as_ref() {
            struct_ser.serialize_field("interval", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamCompositeIndicesServiceRequestV1 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "index_code",
            "indexCode",
            "commodities",
            "interval",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            IndexCode,
            Commodities,
            Interval,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "indexCode" | "index_code" => Ok(GeneratedField::IndexCode),
                            "commodities" => Ok(GeneratedField::Commodities),
                            "interval" => Ok(GeneratedField::Interval),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamCompositeIndicesServiceRequestV1;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamCompositeIndicesServiceRequestV1")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamCompositeIndicesServiceRequestV1, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut index_code__ = None;
                let mut commodities__ = None;
                let mut interval__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::IndexCode => {
                            if index_code__.is_some() {
                                return Err(serde::de::Error::duplicate_field("indexCode"));
                            }
                            index_code__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Commodities => {
                            if commodities__.is_some() {
                                return Err(serde::de::Error::duplicate_field("commodities"));
                            }
                            commodities__ = Some(map_.next_value::<Vec<StreamIndexCommodity>>()?.into_iter().map(|x| x as i32).collect());
                        }
                        GeneratedField::Interval => {
                            if interval__.is_some() {
                                return Err(serde::de::Error::duplicate_field("interval"));
                            }
                            interval__ = map_.next_value()?;
                        }
                    }
                }
                Ok(StreamCompositeIndicesServiceRequestV1 {
                    index_code: index_code__.unwrap_or_default(),
                    commodities: commodities__.unwrap_or_default(),
                    interval: interval__,
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamCompositeIndicesServiceRequestV1", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamCompositeIndicesServiceResponseComposition {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.rate_code.is_empty() {
            len += 1;
        }
        if self.price.is_some() {
            len += 1;
        }
        if self.weight.is_some() {
            len += 1;
        }
        if self.volume.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamCompositeIndicesServiceResponseComposition", len)?;
        if !self.rate_code.is_empty() {
            struct_ser.serialize_field("rateCode", &self.rate_code)?;
        }
        if let Some(v) = self.price.as_ref() {
            struct_ser.serialize_field("price", v)?;
        }
        if let Some(v) = self.weight.as_ref() {
            struct_ser.serialize_field("weight", v)?;
        }
        if let Some(v) = self.volume.as_ref() {
            struct_ser.serialize_field("volume", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamCompositeIndicesServiceResponseComposition {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "rate_code",
            "rateCode",
            "price",
            "weight",
            "volume",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            RateCode,
            Price,
            Weight,
            Volume,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "rateCode" | "rate_code" => Ok(GeneratedField::RateCode),
                            "price" => Ok(GeneratedField::Price),
                            "weight" => Ok(GeneratedField::Weight),
                            "volume" => Ok(GeneratedField::Volume),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamCompositeIndicesServiceResponseComposition;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamCompositeIndicesServiceResponseComposition")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamCompositeIndicesServiceResponseComposition, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut rate_code__ = None;
                let mut price__ = None;
                let mut weight__ = None;
                let mut volume__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::RateCode => {
                            if rate_code__.is_some() {
                                return Err(serde::de::Error::duplicate_field("rateCode"));
                            }
                            rate_code__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Price => {
                            if price__.is_some() {
                                return Err(serde::de::Error::duplicate_field("price"));
                            }
                            price__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::Weight => {
                            if weight__.is_some() {
                                return Err(serde::de::Error::duplicate_field("weight"));
                            }
                            weight__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::Volume => {
                            if volume__.is_some() {
                                return Err(serde::de::Error::duplicate_field("volume"));
                            }
                            volume__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                    }
                }
                Ok(StreamCompositeIndicesServiceResponseComposition {
                    rate_code: rate_code__.unwrap_or_default(),
                    price: price__,
                    weight: weight__,
                    volume: volume__,
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamCompositeIndicesServiceResponseComposition", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamCompositeIndicesServiceResponseData {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.price != 0. {
            len += 1;
        }
        if !self.composition_rates.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamCompositeIndicesServiceResponseData", len)?;
        if self.price != 0. {
            struct_ser.serialize_field("price", &self.price)?;
        }
        if !self.composition_rates.is_empty() {
            struct_ser.serialize_field("compositionRates", &self.composition_rates)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamCompositeIndicesServiceResponseData {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "price",
            "composition_rates",
            "compositionRates",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Price,
            CompositionRates,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "price" => Ok(GeneratedField::Price),
                            "compositionRates" | "composition_rates" => Ok(GeneratedField::CompositionRates),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamCompositeIndicesServiceResponseData;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamCompositeIndicesServiceResponseData")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamCompositeIndicesServiceResponseData, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut price__ = None;
                let mut composition_rates__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Price => {
                            if price__.is_some() {
                                return Err(serde::de::Error::duplicate_field("price"));
                            }
                            price__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::CompositionRates => {
                            if composition_rates__.is_some() {
                                return Err(serde::de::Error::duplicate_field("compositionRates"));
                            }
                            composition_rates__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(StreamCompositeIndicesServiceResponseData {
                    price: price__.unwrap_or_default(),
                    composition_rates: composition_rates__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamCompositeIndicesServiceResponseData", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamCompositeIndicesServiceResponseV1 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.commodity != 0 {
            len += 1;
        }
        if !self.index_code.is_empty() {
            len += 1;
        }
        if self.data.is_some() {
            len += 1;
        }
        if self.start_time.is_some() {
            len += 1;
        }
        if self.end_time.is_some() {
            len += 1;
        }
        if self.ts_event.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamCompositeIndicesServiceResponseV1", len)?;
        if self.commodity != 0 {
            let v = StreamIndexCommodity::try_from(self.commodity)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.commodity)))?;
            struct_ser.serialize_field("commodity", &v)?;
        }
        if !self.index_code.is_empty() {
            struct_ser.serialize_field("indexCode", &self.index_code)?;
        }
        if let Some(v) = self.data.as_ref() {
            struct_ser.serialize_field("data", v)?;
        }
        if let Some(v) = self.start_time.as_ref() {
            struct_ser.serialize_field("startTime", v)?;
        }
        if let Some(v) = self.end_time.as_ref() {
            struct_ser.serialize_field("endTime", v)?;
        }
        if let Some(v) = self.ts_event.as_ref() {
            struct_ser.serialize_field("tsEvent", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamCompositeIndicesServiceResponseV1 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "commodity",
            "index_code",
            "indexCode",
            "data",
            "start_time",
            "startTime",
            "end_time",
            "endTime",
            "ts_event",
            "tsEvent",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Commodity,
            IndexCode,
            Data,
            StartTime,
            EndTime,
            TsEvent,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "commodity" => Ok(GeneratedField::Commodity),
                            "indexCode" | "index_code" => Ok(GeneratedField::IndexCode),
                            "data" => Ok(GeneratedField::Data),
                            "startTime" | "start_time" => Ok(GeneratedField::StartTime),
                            "endTime" | "end_time" => Ok(GeneratedField::EndTime),
                            "tsEvent" | "ts_event" => Ok(GeneratedField::TsEvent),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamCompositeIndicesServiceResponseV1;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamCompositeIndicesServiceResponseV1")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamCompositeIndicesServiceResponseV1, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut commodity__ = None;
                let mut index_code__ = None;
                let mut data__ = None;
                let mut start_time__ = None;
                let mut end_time__ = None;
                let mut ts_event__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Commodity => {
                            if commodity__.is_some() {
                                return Err(serde::de::Error::duplicate_field("commodity"));
                            }
                            commodity__ = Some(map_.next_value::<StreamIndexCommodity>()? as i32);
                        }
                        GeneratedField::IndexCode => {
                            if index_code__.is_some() {
                                return Err(serde::de::Error::duplicate_field("indexCode"));
                            }
                            index_code__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Data => {
                            if data__.is_some() {
                                return Err(serde::de::Error::duplicate_field("data"));
                            }
                            data__ = map_.next_value()?;
                        }
                        GeneratedField::StartTime => {
                            if start_time__.is_some() {
                                return Err(serde::de::Error::duplicate_field("startTime"));
                            }
                            start_time__ = map_.next_value()?;
                        }
                        GeneratedField::EndTime => {
                            if end_time__.is_some() {
                                return Err(serde::de::Error::duplicate_field("endTime"));
                            }
                            end_time__ = map_.next_value()?;
                        }
                        GeneratedField::TsEvent => {
                            if ts_event__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tsEvent"));
                            }
                            ts_event__ = map_.next_value()?;
                        }
                    }
                }
                Ok(StreamCompositeIndicesServiceResponseV1 {
                    commodity: commodity__.unwrap_or_default(),
                    index_code: index_code__.unwrap_or_default(),
                    data: data__,
                    start_time: start_time__,
                    end_time: end_time__,
                    ts_event: ts_event__,
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamCompositeIndicesServiceResponseV1", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamComputeIndexServiceRequestV1 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.index_code.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamComputeIndexServiceRequestV1", len)?;
        if !self.index_code.is_empty() {
            struct_ser.serialize_field("indexCode", &self.index_code)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamComputeIndexServiceRequestV1 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "index_code",
            "indexCode",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            IndexCode,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "indexCode" | "index_code" => Ok(GeneratedField::IndexCode),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamComputeIndexServiceRequestV1;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamComputeIndexServiceRequestV1")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamComputeIndexServiceRequestV1, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut index_code__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::IndexCode => {
                            if index_code__.is_some() {
                                return Err(serde::de::Error::duplicate_field("indexCode"));
                            }
                            index_code__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(StreamComputeIndexServiceRequestV1 {
                    index_code: index_code__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamComputeIndexServiceRequestV1", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamComputeIndexServiceResponseV1 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.index_code.is_empty() {
            len += 1;
        }
        if self.commodity != 0 {
            len += 1;
        }
        if self.interval.is_some() {
            len += 1;
        }
        if !self.quote.is_empty() {
            len += 1;
        }
        if !self.bases.is_empty() {
            len += 1;
        }
        if !self.exchanges.is_empty() {
            len += 1;
        }
        if self.price.is_some() {
            len += 1;
        }
        if !self.methodology.is_empty() {
            len += 1;
        }
        if !self.buckets.is_empty() {
            len += 1;
        }
        if self.fallback_info.is_some() {
            len += 1;
        }
        if self.ts_event.is_some() {
            len += 1;
        }
        if !self.sequence_id.is_empty() {
            len += 1;
        }
        if self.last_ingest_time.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamComputeIndexServiceResponseV1", len)?;
        if !self.index_code.is_empty() {
            struct_ser.serialize_field("indexCode", &self.index_code)?;
        }
        if self.commodity != 0 {
            let v = stream_compute_index_service_response_v1::Commodity::try_from(self.commodity)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.commodity)))?;
            struct_ser.serialize_field("commodity", &v)?;
        }
        if let Some(v) = self.interval.as_ref() {
            struct_ser.serialize_field("interval", v)?;
        }
        if !self.quote.is_empty() {
            struct_ser.serialize_field("quote", &self.quote)?;
        }
        if !self.bases.is_empty() {
            struct_ser.serialize_field("bases", &self.bases)?;
        }
        if !self.exchanges.is_empty() {
            struct_ser.serialize_field("exchanges", &self.exchanges)?;
        }
        if let Some(v) = self.price.as_ref() {
            struct_ser.serialize_field("price", v)?;
        }
        if !self.methodology.is_empty() {
            struct_ser.serialize_field("methodology", &self.methodology)?;
        }
        if !self.buckets.is_empty() {
            struct_ser.serialize_field("buckets", &self.buckets)?;
        }
        if let Some(v) = self.fallback_info.as_ref() {
            struct_ser.serialize_field("fallbackInfo", v)?;
        }
        if let Some(v) = self.ts_event.as_ref() {
            struct_ser.serialize_field("tsEvent", v)?;
        }
        if !self.sequence_id.is_empty() {
            struct_ser.serialize_field("sequenceId", &self.sequence_id)?;
        }
        if let Some(v) = self.last_ingest_time.as_ref() {
            struct_ser.serialize_field("lastIngestTime", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamComputeIndexServiceResponseV1 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "index_code",
            "indexCode",
            "commodity",
            "interval",
            "quote",
            "bases",
            "exchanges",
            "price",
            "methodology",
            "buckets",
            "fallback_info",
            "fallbackInfo",
            "ts_event",
            "tsEvent",
            "sequence_id",
            "sequenceId",
            "last_ingest_time",
            "lastIngestTime",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            IndexCode,
            Commodity,
            Interval,
            Quote,
            Bases,
            Exchanges,
            Price,
            Methodology,
            Buckets,
            FallbackInfo,
            TsEvent,
            SequenceId,
            LastIngestTime,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "indexCode" | "index_code" => Ok(GeneratedField::IndexCode),
                            "commodity" => Ok(GeneratedField::Commodity),
                            "interval" => Ok(GeneratedField::Interval),
                            "quote" => Ok(GeneratedField::Quote),
                            "bases" => Ok(GeneratedField::Bases),
                            "exchanges" => Ok(GeneratedField::Exchanges),
                            "price" => Ok(GeneratedField::Price),
                            "methodology" => Ok(GeneratedField::Methodology),
                            "buckets" => Ok(GeneratedField::Buckets),
                            "fallbackInfo" | "fallback_info" => Ok(GeneratedField::FallbackInfo),
                            "tsEvent" | "ts_event" => Ok(GeneratedField::TsEvent),
                            "sequenceId" | "sequence_id" => Ok(GeneratedField::SequenceId),
                            "lastIngestTime" | "last_ingest_time" => Ok(GeneratedField::LastIngestTime),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamComputeIndexServiceResponseV1;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamComputeIndexServiceResponseV1")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamComputeIndexServiceResponseV1, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut index_code__ = None;
                let mut commodity__ = None;
                let mut interval__ = None;
                let mut quote__ = None;
                let mut bases__ = None;
                let mut exchanges__ = None;
                let mut price__ = None;
                let mut methodology__ = None;
                let mut buckets__ = None;
                let mut fallback_info__ = None;
                let mut ts_event__ = None;
                let mut sequence_id__ = None;
                let mut last_ingest_time__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::IndexCode => {
                            if index_code__.is_some() {
                                return Err(serde::de::Error::duplicate_field("indexCode"));
                            }
                            index_code__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Commodity => {
                            if commodity__.is_some() {
                                return Err(serde::de::Error::duplicate_field("commodity"));
                            }
                            commodity__ = Some(map_.next_value::<stream_compute_index_service_response_v1::Commodity>()? as i32);
                        }
                        GeneratedField::Interval => {
                            if interval__.is_some() {
                                return Err(serde::de::Error::duplicate_field("interval"));
                            }
                            interval__ = map_.next_value()?;
                        }
                        GeneratedField::Quote => {
                            if quote__.is_some() {
                                return Err(serde::de::Error::duplicate_field("quote"));
                            }
                            quote__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Bases => {
                            if bases__.is_some() {
                                return Err(serde::de::Error::duplicate_field("bases"));
                            }
                            bases__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Exchanges => {
                            if exchanges__.is_some() {
                                return Err(serde::de::Error::duplicate_field("exchanges"));
                            }
                            exchanges__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Price => {
                            if price__.is_some() {
                                return Err(serde::de::Error::duplicate_field("price"));
                            }
                            price__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::Methodology => {
                            if methodology__.is_some() {
                                return Err(serde::de::Error::duplicate_field("methodology"));
                            }
                            methodology__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Buckets => {
                            if buckets__.is_some() {
                                return Err(serde::de::Error::duplicate_field("buckets"));
                            }
                            buckets__ = Some(map_.next_value()?);
                        }
                        GeneratedField::FallbackInfo => {
                            if fallback_info__.is_some() {
                                return Err(serde::de::Error::duplicate_field("fallbackInfo"));
                            }
                            fallback_info__ = map_.next_value()?;
                        }
                        GeneratedField::TsEvent => {
                            if ts_event__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tsEvent"));
                            }
                            ts_event__ = map_.next_value()?;
                        }
                        GeneratedField::SequenceId => {
                            if sequence_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sequenceId"));
                            }
                            sequence_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::LastIngestTime => {
                            if last_ingest_time__.is_some() {
                                return Err(serde::de::Error::duplicate_field("lastIngestTime"));
                            }
                            last_ingest_time__ = map_.next_value()?;
                        }
                    }
                }
                Ok(StreamComputeIndexServiceResponseV1 {
                    index_code: index_code__.unwrap_or_default(),
                    commodity: commodity__.unwrap_or_default(),
                    interval: interval__,
                    quote: quote__.unwrap_or_default(),
                    bases: bases__.unwrap_or_default(),
                    exchanges: exchanges__.unwrap_or_default(),
                    price: price__,
                    methodology: methodology__.unwrap_or_default(),
                    buckets: buckets__.unwrap_or_default(),
                    fallback_info: fallback_info__,
                    ts_event: ts_event__,
                    sequence_id: sequence_id__.unwrap_or_default(),
                    last_ingest_time: last_ingest_time__,
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamComputeIndexServiceResponseV1", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for stream_compute_index_service_response_v1::Commodity {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::SicUnknown => "SIC_UNKNOWN",
            Self::SicRealTime => "SIC_REAL_TIME",
            Self::SicHourlyFixing => "SIC_HOURLY_FIXING",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for stream_compute_index_service_response_v1::Commodity {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "SIC_UNKNOWN",
            "SIC_REAL_TIME",
            "SIC_HOURLY_FIXING",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = stream_compute_index_service_response_v1::Commodity;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(formatter, "expected one of: {:?}", &FIELDS)
            }

            fn visit_i64<E>(self, v: i64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Signed(v), &self)
                    })
            }

            fn visit_u64<E>(self, v: u64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Unsigned(v), &self)
                    })
            }

            fn visit_str<E>(self, value: &str) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                match value {
                    "SIC_UNKNOWN" => Ok(stream_compute_index_service_response_v1::Commodity::SicUnknown),
                    "SIC_REAL_TIME" => Ok(stream_compute_index_service_response_v1::Commodity::SicRealTime),
                    "SIC_HOURLY_FIXING" => Ok(stream_compute_index_service_response_v1::Commodity::SicHourlyFixing),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for StreamConstantDurationIndicesServiceRequestV1 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.index_code.is_empty() {
            len += 1;
        }
        if !self.commodities.is_empty() {
            len += 1;
        }
        if self.interval.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamConstantDurationIndicesServiceRequestV1", len)?;
        if !self.index_code.is_empty() {
            struct_ser.serialize_field("indexCode", &self.index_code)?;
        }
        if !self.commodities.is_empty() {
            let v = self.commodities.iter().cloned().map(|v| {
                StreamIndexCommodity::try_from(v)
                    .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", v)))
                }).collect::<std::result::Result<Vec<_>, _>>()?;
            struct_ser.serialize_field("commodities", &v)?;
        }
        if let Some(v) = self.interval.as_ref() {
            struct_ser.serialize_field("interval", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamConstantDurationIndicesServiceRequestV1 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "index_code",
            "indexCode",
            "commodities",
            "interval",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            IndexCode,
            Commodities,
            Interval,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "indexCode" | "index_code" => Ok(GeneratedField::IndexCode),
                            "commodities" => Ok(GeneratedField::Commodities),
                            "interval" => Ok(GeneratedField::Interval),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamConstantDurationIndicesServiceRequestV1;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamConstantDurationIndicesServiceRequestV1")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamConstantDurationIndicesServiceRequestV1, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut index_code__ = None;
                let mut commodities__ = None;
                let mut interval__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::IndexCode => {
                            if index_code__.is_some() {
                                return Err(serde::de::Error::duplicate_field("indexCode"));
                            }
                            index_code__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Commodities => {
                            if commodities__.is_some() {
                                return Err(serde::de::Error::duplicate_field("commodities"));
                            }
                            commodities__ = Some(map_.next_value::<Vec<StreamIndexCommodity>>()?.into_iter().map(|x| x as i32).collect());
                        }
                        GeneratedField::Interval => {
                            if interval__.is_some() {
                                return Err(serde::de::Error::duplicate_field("interval"));
                            }
                            interval__ = map_.next_value()?;
                        }
                    }
                }
                Ok(StreamConstantDurationIndicesServiceRequestV1 {
                    index_code: index_code__.unwrap_or_default(),
                    commodities: commodities__.unwrap_or_default(),
                    interval: interval__,
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamConstantDurationIndicesServiceRequestV1", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamConstantDurationIndicesServiceResponseComposition {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.base.is_empty() {
            len += 1;
        }
        if !self.quote.is_empty() {
            len += 1;
        }
        if !self.data.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamConstantDurationIndicesServiceResponseComposition", len)?;
        if !self.base.is_empty() {
            struct_ser.serialize_field("base", &self.base)?;
        }
        if !self.quote.is_empty() {
            struct_ser.serialize_field("quote", &self.quote)?;
        }
        if !self.data.is_empty() {
            struct_ser.serialize_field("data", &self.data)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamConstantDurationIndicesServiceResponseComposition {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "base",
            "quote",
            "data",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Base,
            Quote,
            Data,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "base" => Ok(GeneratedField::Base),
                            "quote" => Ok(GeneratedField::Quote),
                            "data" => Ok(GeneratedField::Data),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamConstantDurationIndicesServiceResponseComposition;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamConstantDurationIndicesServiceResponseComposition")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamConstantDurationIndicesServiceResponseComposition, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut base__ = None;
                let mut quote__ = None;
                let mut data__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Base => {
                            if base__.is_some() {
                                return Err(serde::de::Error::duplicate_field("base"));
                            }
                            base__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Quote => {
                            if quote__.is_some() {
                                return Err(serde::de::Error::duplicate_field("quote"));
                            }
                            quote__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Data => {
                            if data__.is_some() {
                                return Err(serde::de::Error::duplicate_field("data"));
                            }
                            data__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(StreamConstantDurationIndicesServiceResponseComposition {
                    base: base__.unwrap_or_default(),
                    quote: quote__.unwrap_or_default(),
                    data: data__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamConstantDurationIndicesServiceResponseComposition", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamConstantDurationIndicesServiceResponseV1 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.commodity != 0 {
            len += 1;
        }
        if !self.index_code.is_empty() {
            len += 1;
        }
        if self.composition.is_some() {
            len += 1;
        }
        if self.start_time.is_some() {
            len += 1;
        }
        if self.end_time.is_some() {
            len += 1;
        }
        if self.ts_event.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamConstantDurationIndicesServiceResponseV1", len)?;
        if self.commodity != 0 {
            let v = StreamIndexCommodity::try_from(self.commodity)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.commodity)))?;
            struct_ser.serialize_field("commodity", &v)?;
        }
        if !self.index_code.is_empty() {
            struct_ser.serialize_field("indexCode", &self.index_code)?;
        }
        if let Some(v) = self.composition.as_ref() {
            struct_ser.serialize_field("composition", v)?;
        }
        if let Some(v) = self.start_time.as_ref() {
            struct_ser.serialize_field("startTime", v)?;
        }
        if let Some(v) = self.end_time.as_ref() {
            struct_ser.serialize_field("endTime", v)?;
        }
        if let Some(v) = self.ts_event.as_ref() {
            struct_ser.serialize_field("tsEvent", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamConstantDurationIndicesServiceResponseV1 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "commodity",
            "index_code",
            "indexCode",
            "composition",
            "start_time",
            "startTime",
            "end_time",
            "endTime",
            "ts_event",
            "tsEvent",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Commodity,
            IndexCode,
            Composition,
            StartTime,
            EndTime,
            TsEvent,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "commodity" => Ok(GeneratedField::Commodity),
                            "indexCode" | "index_code" => Ok(GeneratedField::IndexCode),
                            "composition" => Ok(GeneratedField::Composition),
                            "startTime" | "start_time" => Ok(GeneratedField::StartTime),
                            "endTime" | "end_time" => Ok(GeneratedField::EndTime),
                            "tsEvent" | "ts_event" => Ok(GeneratedField::TsEvent),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamConstantDurationIndicesServiceResponseV1;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamConstantDurationIndicesServiceResponseV1")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamConstantDurationIndicesServiceResponseV1, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut commodity__ = None;
                let mut index_code__ = None;
                let mut composition__ = None;
                let mut start_time__ = None;
                let mut end_time__ = None;
                let mut ts_event__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Commodity => {
                            if commodity__.is_some() {
                                return Err(serde::de::Error::duplicate_field("commodity"));
                            }
                            commodity__ = Some(map_.next_value::<StreamIndexCommodity>()? as i32);
                        }
                        GeneratedField::IndexCode => {
                            if index_code__.is_some() {
                                return Err(serde::de::Error::duplicate_field("indexCode"));
                            }
                            index_code__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Composition => {
                            if composition__.is_some() {
                                return Err(serde::de::Error::duplicate_field("composition"));
                            }
                            composition__ = map_.next_value()?;
                        }
                        GeneratedField::StartTime => {
                            if start_time__.is_some() {
                                return Err(serde::de::Error::duplicate_field("startTime"));
                            }
                            start_time__ = map_.next_value()?;
                        }
                        GeneratedField::EndTime => {
                            if end_time__.is_some() {
                                return Err(serde::de::Error::duplicate_field("endTime"));
                            }
                            end_time__ = map_.next_value()?;
                        }
                        GeneratedField::TsEvent => {
                            if ts_event__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tsEvent"));
                            }
                            ts_event__ = map_.next_value()?;
                        }
                    }
                }
                Ok(StreamConstantDurationIndicesServiceResponseV1 {
                    commodity: commodity__.unwrap_or_default(),
                    index_code: index_code__.unwrap_or_default(),
                    composition: composition__,
                    start_time: start_time__,
                    end_time: end_time__,
                    ts_event: ts_event__,
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamConstantDurationIndicesServiceResponseV1", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamDerivativesInstrumentCommodityKindV1 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::SdickUnknown => "SDICK_UNKNOWN",
            Self::SdickPrice => "SDICK_PRICE",
            Self::SdickRisk => "SDICK_RISK",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for StreamDerivativesInstrumentCommodityKindV1 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "SDICK_UNKNOWN",
            "SDICK_PRICE",
            "SDICK_RISK",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamDerivativesInstrumentCommodityKindV1;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(formatter, "expected one of: {:?}", &FIELDS)
            }

            fn visit_i64<E>(self, v: i64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Signed(v), &self)
                    })
            }

            fn visit_u64<E>(self, v: u64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Unsigned(v), &self)
                    })
            }

            fn visit_str<E>(self, value: &str) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                match value {
                    "SDICK_UNKNOWN" => Ok(StreamDerivativesInstrumentCommodityKindV1::SdickUnknown),
                    "SDICK_PRICE" => Ok(StreamDerivativesInstrumentCommodityKindV1::SdickPrice),
                    "SDICK_RISK" => Ok(StreamDerivativesInstrumentCommodityKindV1::SdickRisk),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for StreamDerivativesInstrumentMetricsRequestV1 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.instrument_criteria.is_some() {
            len += 1;
        }
        if !self.commodities.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamDerivativesInstrumentMetricsRequestV1", len)?;
        if let Some(v) = self.instrument_criteria.as_ref() {
            struct_ser.serialize_field("instrumentCriteria", v)?;
        }
        if !self.commodities.is_empty() {
            let v = self.commodities.iter().cloned().map(|v| {
                StreamDerivativesInstrumentCommodityKindV1::try_from(v)
                    .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", v)))
                }).collect::<std::result::Result<Vec<_>, _>>()?;
            struct_ser.serialize_field("commodities", &v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamDerivativesInstrumentMetricsRequestV1 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "instrument_criteria",
            "instrumentCriteria",
            "commodities",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            InstrumentCriteria,
            Commodities,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "instrumentCriteria" | "instrument_criteria" => Ok(GeneratedField::InstrumentCriteria),
                            "commodities" => Ok(GeneratedField::Commodities),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamDerivativesInstrumentMetricsRequestV1;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamDerivativesInstrumentMetricsRequestV1")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamDerivativesInstrumentMetricsRequestV1, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut instrument_criteria__ = None;
                let mut commodities__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::InstrumentCriteria => {
                            if instrument_criteria__.is_some() {
                                return Err(serde::de::Error::duplicate_field("instrumentCriteria"));
                            }
                            instrument_criteria__ = map_.next_value()?;
                        }
                        GeneratedField::Commodities => {
                            if commodities__.is_some() {
                                return Err(serde::de::Error::duplicate_field("commodities"));
                            }
                            commodities__ = Some(map_.next_value::<Vec<StreamDerivativesInstrumentCommodityKindV1>>()?.into_iter().map(|x| x as i32).collect());
                        }
                    }
                }
                Ok(StreamDerivativesInstrumentMetricsRequestV1 {
                    instrument_criteria: instrument_criteria__,
                    commodities: commodities__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamDerivativesInstrumentMetricsRequestV1", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamDerivativesInstrumentMetricsResponseV1 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.value.is_empty() {
            len += 1;
        }
        if !self.legacy_symbol.is_empty() {
            len += 1;
        }
        if !self.exchange.is_empty() {
            len += 1;
        }
        if !self.commodity.is_empty() {
            len += 1;
        }
        if self.commodity_kind != 0 {
            len += 1;
        }
        if self.ts_collection.is_some() {
            len += 1;
        }
        if self.ts_event.is_some() {
            len += 1;
        }
        if self.ts_exchange.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamDerivativesInstrumentMetricsResponseV1", len)?;
        if !self.value.is_empty() {
            struct_ser.serialize_field("value", &self.value)?;
        }
        if !self.legacy_symbol.is_empty() {
            struct_ser.serialize_field("legacySymbol", &self.legacy_symbol)?;
        }
        if !self.exchange.is_empty() {
            struct_ser.serialize_field("exchange", &self.exchange)?;
        }
        if !self.commodity.is_empty() {
            struct_ser.serialize_field("commodity", &self.commodity)?;
        }
        if self.commodity_kind != 0 {
            let v = StreamDerivativesInstrumentCommodityKindV1::try_from(self.commodity_kind)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.commodity_kind)))?;
            struct_ser.serialize_field("commodityKind", &v)?;
        }
        if let Some(v) = self.ts_collection.as_ref() {
            struct_ser.serialize_field("tsCollection", v)?;
        }
        if let Some(v) = self.ts_event.as_ref() {
            struct_ser.serialize_field("tsEvent", v)?;
        }
        if let Some(v) = self.ts_exchange.as_ref() {
            struct_ser.serialize_field("tsExchange", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamDerivativesInstrumentMetricsResponseV1 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "value",
            "legacy_symbol",
            "legacySymbol",
            "exchange",
            "commodity",
            "commodity_kind",
            "commodityKind",
            "ts_collection",
            "tsCollection",
            "ts_event",
            "tsEvent",
            "ts_exchange",
            "tsExchange",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Value,
            LegacySymbol,
            Exchange,
            Commodity,
            CommodityKind,
            TsCollection,
            TsEvent,
            TsExchange,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "value" => Ok(GeneratedField::Value),
                            "legacySymbol" | "legacy_symbol" => Ok(GeneratedField::LegacySymbol),
                            "exchange" => Ok(GeneratedField::Exchange),
                            "commodity" => Ok(GeneratedField::Commodity),
                            "commodityKind" | "commodity_kind" => Ok(GeneratedField::CommodityKind),
                            "tsCollection" | "ts_collection" => Ok(GeneratedField::TsCollection),
                            "tsEvent" | "ts_event" => Ok(GeneratedField::TsEvent),
                            "tsExchange" | "ts_exchange" => Ok(GeneratedField::TsExchange),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamDerivativesInstrumentMetricsResponseV1;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamDerivativesInstrumentMetricsResponseV1")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamDerivativesInstrumentMetricsResponseV1, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut value__ = None;
                let mut legacy_symbol__ = None;
                let mut exchange__ = None;
                let mut commodity__ = None;
                let mut commodity_kind__ = None;
                let mut ts_collection__ = None;
                let mut ts_event__ = None;
                let mut ts_exchange__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Value => {
                            if value__.is_some() {
                                return Err(serde::de::Error::duplicate_field("value"));
                            }
                            value__ = Some(map_.next_value()?);
                        }
                        GeneratedField::LegacySymbol => {
                            if legacy_symbol__.is_some() {
                                return Err(serde::de::Error::duplicate_field("legacySymbol"));
                            }
                            legacy_symbol__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Exchange => {
                            if exchange__.is_some() {
                                return Err(serde::de::Error::duplicate_field("exchange"));
                            }
                            exchange__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Commodity => {
                            if commodity__.is_some() {
                                return Err(serde::de::Error::duplicate_field("commodity"));
                            }
                            commodity__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CommodityKind => {
                            if commodity_kind__.is_some() {
                                return Err(serde::de::Error::duplicate_field("commodityKind"));
                            }
                            commodity_kind__ = Some(map_.next_value::<StreamDerivativesInstrumentCommodityKindV1>()? as i32);
                        }
                        GeneratedField::TsCollection => {
                            if ts_collection__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tsCollection"));
                            }
                            ts_collection__ = map_.next_value()?;
                        }
                        GeneratedField::TsEvent => {
                            if ts_event__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tsEvent"));
                            }
                            ts_event__ = map_.next_value()?;
                        }
                        GeneratedField::TsExchange => {
                            if ts_exchange__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tsExchange"));
                            }
                            ts_exchange__ = map_.next_value()?;
                        }
                    }
                }
                Ok(StreamDerivativesInstrumentMetricsResponseV1 {
                    value: value__.unwrap_or_default(),
                    legacy_symbol: legacy_symbol__.unwrap_or_default(),
                    exchange: exchange__.unwrap_or_default(),
                    commodity: commodity__.unwrap_or_default(),
                    commodity_kind: commodity_kind__.unwrap_or_default(),
                    ts_collection: ts_collection__,
                    ts_event: ts_event__,
                    ts_exchange: ts_exchange__,
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamDerivativesInstrumentMetricsResponseV1", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamEvmOracleServiceRequestV1 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.instrument_ids.is_empty() {
            len += 1;
        }
        if !self.blockchain.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamEvmOracleServiceRequestV1", len)?;
        if !self.instrument_ids.is_empty() {
            struct_ser.serialize_field("instrumentIds", &self.instrument_ids)?;
        }
        if !self.blockchain.is_empty() {
            struct_ser.serialize_field("blockchain", &self.blockchain)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamEvmOracleServiceRequestV1 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "instrument_ids",
            "instrumentIds",
            "blockchain",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            InstrumentIds,
            Blockchain,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "instrumentIds" | "instrument_ids" => Ok(GeneratedField::InstrumentIds),
                            "blockchain" => Ok(GeneratedField::Blockchain),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamEvmOracleServiceRequestV1;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamEvmOracleServiceRequestV1")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamEvmOracleServiceRequestV1, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut instrument_ids__ = None;
                let mut blockchain__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::InstrumentIds => {
                            if instrument_ids__.is_some() {
                                return Err(serde::de::Error::duplicate_field("instrumentIds"));
                            }
                            instrument_ids__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Blockchain => {
                            if blockchain__.is_some() {
                                return Err(serde::de::Error::duplicate_field("blockchain"));
                            }
                            blockchain__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(StreamEvmOracleServiceRequestV1 {
                    instrument_ids: instrument_ids__.unwrap_or_default(),
                    blockchain: blockchain__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamEvmOracleServiceRequestV1", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamEvmOracleServiceResponseV1 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.asset_class.is_some() {
            len += 1;
        }
        if !self.instrument_id.is_empty() {
            len += 1;
        }
        if self.price.is_some() {
            len += 1;
        }
        if self.decimal != 0 {
            len += 1;
        }
        if self.timestamp != 0 {
            len += 1;
        }
        if !self.signature.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamEvmOracleServiceResponseV1", len)?;
        if let Some(v) = self.asset_class.as_ref() {
            struct_ser.serialize_field("assetClass", v)?;
        }
        if !self.instrument_id.is_empty() {
            struct_ser.serialize_field("instrumentId", &self.instrument_id)?;
        }
        if let Some(v) = self.price.as_ref() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("price", ToString::to_string(&v).as_str())?;
        }
        if self.decimal != 0 {
            struct_ser.serialize_field("decimal", &self.decimal)?;
        }
        if self.timestamp != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("timestamp", ToString::to_string(&self.timestamp).as_str())?;
        }
        if !self.signature.is_empty() {
            struct_ser.serialize_field("signature", &self.signature)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamEvmOracleServiceResponseV1 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "asset_class",
            "assetClass",
            "instrument_id",
            "instrumentId",
            "price",
            "decimal",
            "timestamp",
            "signature",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            AssetClass,
            InstrumentId,
            Price,
            Decimal,
            Timestamp,
            Signature,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "assetClass" | "asset_class" => Ok(GeneratedField::AssetClass),
                            "instrumentId" | "instrument_id" => Ok(GeneratedField::InstrumentId),
                            "price" => Ok(GeneratedField::Price),
                            "decimal" => Ok(GeneratedField::Decimal),
                            "timestamp" => Ok(GeneratedField::Timestamp),
                            "signature" => Ok(GeneratedField::Signature),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamEvmOracleServiceResponseV1;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamEvmOracleServiceResponseV1")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamEvmOracleServiceResponseV1, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut asset_class__ = None;
                let mut instrument_id__ = None;
                let mut price__ = None;
                let mut decimal__ = None;
                let mut timestamp__ = None;
                let mut signature__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::AssetClass => {
                            if asset_class__.is_some() {
                                return Err(serde::de::Error::duplicate_field("assetClass"));
                            }
                            asset_class__ = map_.next_value()?;
                        }
                        GeneratedField::InstrumentId => {
                            if instrument_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("instrumentId"));
                            }
                            instrument_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Price => {
                            if price__.is_some() {
                                return Err(serde::de::Error::duplicate_field("price"));
                            }
                            price__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::Decimal => {
                            if decimal__.is_some() {
                                return Err(serde::de::Error::duplicate_field("decimal"));
                            }
                            decimal__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Timestamp => {
                            if timestamp__.is_some() {
                                return Err(serde::de::Error::duplicate_field("timestamp"));
                            }
                            timestamp__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Signature => {
                            if signature__.is_some() {
                                return Err(serde::de::Error::duplicate_field("signature"));
                            }
                            signature__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(StreamEvmOracleServiceResponseV1 {
                    asset_class: asset_class__,
                    instrument_id: instrument_id__.unwrap_or_default(),
                    price: price__,
                    decimal: decimal__.unwrap_or_default(),
                    timestamp: timestamp__.unwrap_or_default(),
                    signature: signature__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamEvmOracleServiceResponseV1", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamExoticIndicesPosition {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::SeipPositionUnknown => "SEIP_POSITION_UNKNOWN",
            Self::SeipLong => "SEIP_LONG",
            Self::SeipShort => "SEIP_SHORT",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for StreamExoticIndicesPosition {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "SEIP_POSITION_UNKNOWN",
            "SEIP_LONG",
            "SEIP_SHORT",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamExoticIndicesPosition;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(formatter, "expected one of: {:?}", &FIELDS)
            }

            fn visit_i64<E>(self, v: i64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Signed(v), &self)
                    })
            }

            fn visit_u64<E>(self, v: u64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Unsigned(v), &self)
                    })
            }

            fn visit_str<E>(self, value: &str) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                match value {
                    "SEIP_POSITION_UNKNOWN" => Ok(StreamExoticIndicesPosition::SeipPositionUnknown),
                    "SEIP_LONG" => Ok(StreamExoticIndicesPosition::SeipLong),
                    "SEIP_SHORT" => Ok(StreamExoticIndicesPosition::SeipShort),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for StreamExoticIndicesServiceRequestV1 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.index_code.is_empty() {
            len += 1;
        }
        if !self.commodities.is_empty() {
            len += 1;
        }
        if self.interval.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamExoticIndicesServiceRequestV1", len)?;
        if !self.index_code.is_empty() {
            struct_ser.serialize_field("indexCode", &self.index_code)?;
        }
        if !self.commodities.is_empty() {
            let v = self.commodities.iter().cloned().map(|v| {
                StreamIndexCommodity::try_from(v)
                    .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", v)))
                }).collect::<std::result::Result<Vec<_>, _>>()?;
            struct_ser.serialize_field("commodities", &v)?;
        }
        if let Some(v) = self.interval.as_ref() {
            struct_ser.serialize_field("interval", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamExoticIndicesServiceRequestV1 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "index_code",
            "indexCode",
            "commodities",
            "interval",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            IndexCode,
            Commodities,
            Interval,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "indexCode" | "index_code" => Ok(GeneratedField::IndexCode),
                            "commodities" => Ok(GeneratedField::Commodities),
                            "interval" => Ok(GeneratedField::Interval),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamExoticIndicesServiceRequestV1;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamExoticIndicesServiceRequestV1")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamExoticIndicesServiceRequestV1, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut index_code__ = None;
                let mut commodities__ = None;
                let mut interval__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::IndexCode => {
                            if index_code__.is_some() {
                                return Err(serde::de::Error::duplicate_field("indexCode"));
                            }
                            index_code__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Commodities => {
                            if commodities__.is_some() {
                                return Err(serde::de::Error::duplicate_field("commodities"));
                            }
                            commodities__ = Some(map_.next_value::<Vec<StreamIndexCommodity>>()?.into_iter().map(|x| x as i32).collect());
                        }
                        GeneratedField::Interval => {
                            if interval__.is_some() {
                                return Err(serde::de::Error::duplicate_field("interval"));
                            }
                            interval__ = map_.next_value()?;
                        }
                    }
                }
                Ok(StreamExoticIndicesServiceRequestV1 {
                    index_code: index_code__.unwrap_or_default(),
                    commodities: commodities__.unwrap_or_default(),
                    interval: interval__,
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamExoticIndicesServiceRequestV1", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamExoticIndicesServiceResponseComposition {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.underlying_instrument.is_empty() {
            len += 1;
        }
        if !self.base.is_empty() {
            len += 1;
        }
        if !self.quote.is_empty() {
            len += 1;
        }
        if !self.currency_conversion.is_empty() {
            len += 1;
        }
        if self.ts_event.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamExoticIndicesServiceResponseComposition", len)?;
        if !self.underlying_instrument.is_empty() {
            struct_ser.serialize_field("underlyingInstrument", &self.underlying_instrument)?;
        }
        if !self.base.is_empty() {
            struct_ser.serialize_field("base", &self.base)?;
        }
        if !self.quote.is_empty() {
            struct_ser.serialize_field("quote", &self.quote)?;
        }
        if !self.currency_conversion.is_empty() {
            struct_ser.serialize_field("currencyConversion", &self.currency_conversion)?;
        }
        if let Some(v) = self.ts_event.as_ref() {
            struct_ser.serialize_field("tsEvent", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamExoticIndicesServiceResponseComposition {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "underlying_instrument",
            "underlyingInstrument",
            "base",
            "quote",
            "currency_conversion",
            "currencyConversion",
            "ts_event",
            "tsEvent",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            UnderlyingInstrument,
            Base,
            Quote,
            CurrencyConversion,
            TsEvent,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "underlyingInstrument" | "underlying_instrument" => Ok(GeneratedField::UnderlyingInstrument),
                            "base" => Ok(GeneratedField::Base),
                            "quote" => Ok(GeneratedField::Quote),
                            "currencyConversion" | "currency_conversion" => Ok(GeneratedField::CurrencyConversion),
                            "tsEvent" | "ts_event" => Ok(GeneratedField::TsEvent),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamExoticIndicesServiceResponseComposition;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamExoticIndicesServiceResponseComposition")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamExoticIndicesServiceResponseComposition, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut underlying_instrument__ = None;
                let mut base__ = None;
                let mut quote__ = None;
                let mut currency_conversion__ = None;
                let mut ts_event__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::UnderlyingInstrument => {
                            if underlying_instrument__.is_some() {
                                return Err(serde::de::Error::duplicate_field("underlyingInstrument"));
                            }
                            underlying_instrument__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Base => {
                            if base__.is_some() {
                                return Err(serde::de::Error::duplicate_field("base"));
                            }
                            base__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Quote => {
                            if quote__.is_some() {
                                return Err(serde::de::Error::duplicate_field("quote"));
                            }
                            quote__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CurrencyConversion => {
                            if currency_conversion__.is_some() {
                                return Err(serde::de::Error::duplicate_field("currencyConversion"));
                            }
                            currency_conversion__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TsEvent => {
                            if ts_event__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tsEvent"));
                            }
                            ts_event__ = map_.next_value()?;
                        }
                    }
                }
                Ok(StreamExoticIndicesServiceResponseComposition {
                    underlying_instrument: underlying_instrument__.unwrap_or_default(),
                    base: base__.unwrap_or_default(),
                    quote: quote__.unwrap_or_default(),
                    currency_conversion: currency_conversion__.unwrap_or_default(),
                    ts_event: ts_event__,
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamExoticIndicesServiceResponseComposition", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamExoticIndicesServiceResponsePair {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.underlying_instrument.is_empty() {
            len += 1;
        }
        if self.underlying_price.is_some() {
            len += 1;
        }
        if self.weighting_factor != 0. {
            len += 1;
        }
        if self.capping_factor != 0. {
            len += 1;
        }
        if self.currency_conversion_factor != 0. {
            len += 1;
        }
        if self.position != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamExoticIndicesServiceResponsePair", len)?;
        if !self.underlying_instrument.is_empty() {
            struct_ser.serialize_field("underlyingInstrument", &self.underlying_instrument)?;
        }
        if let Some(v) = self.underlying_price.as_ref() {
            struct_ser.serialize_field("underlyingPrice", v)?;
        }
        if self.weighting_factor != 0. {
            struct_ser.serialize_field("weightingFactor", &self.weighting_factor)?;
        }
        if self.capping_factor != 0. {
            struct_ser.serialize_field("cappingFactor", &self.capping_factor)?;
        }
        if self.currency_conversion_factor != 0. {
            struct_ser.serialize_field("currencyConversionFactor", &self.currency_conversion_factor)?;
        }
        if self.position != 0 {
            let v = StreamExoticIndicesPosition::try_from(self.position)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.position)))?;
            struct_ser.serialize_field("position", &v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamExoticIndicesServiceResponsePair {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "underlying_instrument",
            "underlyingInstrument",
            "underlying_price",
            "underlyingPrice",
            "weighting_factor",
            "weightingFactor",
            "capping_factor",
            "cappingFactor",
            "currency_conversion_factor",
            "currencyConversionFactor",
            "position",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            UnderlyingInstrument,
            UnderlyingPrice,
            WeightingFactor,
            CappingFactor,
            CurrencyConversionFactor,
            Position,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "underlyingInstrument" | "underlying_instrument" => Ok(GeneratedField::UnderlyingInstrument),
                            "underlyingPrice" | "underlying_price" => Ok(GeneratedField::UnderlyingPrice),
                            "weightingFactor" | "weighting_factor" => Ok(GeneratedField::WeightingFactor),
                            "cappingFactor" | "capping_factor" => Ok(GeneratedField::CappingFactor),
                            "currencyConversionFactor" | "currency_conversion_factor" => Ok(GeneratedField::CurrencyConversionFactor),
                            "position" => Ok(GeneratedField::Position),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamExoticIndicesServiceResponsePair;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamExoticIndicesServiceResponsePair")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamExoticIndicesServiceResponsePair, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut underlying_instrument__ = None;
                let mut underlying_price__ = None;
                let mut weighting_factor__ = None;
                let mut capping_factor__ = None;
                let mut currency_conversion_factor__ = None;
                let mut position__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::UnderlyingInstrument => {
                            if underlying_instrument__.is_some() {
                                return Err(serde::de::Error::duplicate_field("underlyingInstrument"));
                            }
                            underlying_instrument__ = Some(map_.next_value()?);
                        }
                        GeneratedField::UnderlyingPrice => {
                            if underlying_price__.is_some() {
                                return Err(serde::de::Error::duplicate_field("underlyingPrice"));
                            }
                            underlying_price__ = map_.next_value()?;
                        }
                        GeneratedField::WeightingFactor => {
                            if weighting_factor__.is_some() {
                                return Err(serde::de::Error::duplicate_field("weightingFactor"));
                            }
                            weighting_factor__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::CappingFactor => {
                            if capping_factor__.is_some() {
                                return Err(serde::de::Error::duplicate_field("cappingFactor"));
                            }
                            capping_factor__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::CurrencyConversionFactor => {
                            if currency_conversion_factor__.is_some() {
                                return Err(serde::de::Error::duplicate_field("currencyConversionFactor"));
                            }
                            currency_conversion_factor__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Position => {
                            if position__.is_some() {
                                return Err(serde::de::Error::duplicate_field("position"));
                            }
                            position__ = Some(map_.next_value::<StreamExoticIndicesPosition>()? as i32);
                        }
                    }
                }
                Ok(StreamExoticIndicesServiceResponsePair {
                    underlying_instrument: underlying_instrument__.unwrap_or_default(),
                    underlying_price: underlying_price__,
                    weighting_factor: weighting_factor__.unwrap_or_default(),
                    capping_factor: capping_factor__.unwrap_or_default(),
                    currency_conversion_factor: currency_conversion_factor__.unwrap_or_default(),
                    position: position__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamExoticIndicesServiceResponsePair", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamExoticIndicesServiceResponsePrices {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.index_value != 0. {
            len += 1;
        }
        if self.divisor != 0. {
            len += 1;
        }
        if !self.pairs.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamExoticIndicesServiceResponsePrices", len)?;
        if self.index_value != 0. {
            struct_ser.serialize_field("indexValue", &self.index_value)?;
        }
        if self.divisor != 0. {
            struct_ser.serialize_field("divisor", &self.divisor)?;
        }
        if !self.pairs.is_empty() {
            struct_ser.serialize_field("pairs", &self.pairs)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamExoticIndicesServiceResponsePrices {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "index_value",
            "indexValue",
            "divisor",
            "pairs",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            IndexValue,
            Divisor,
            Pairs,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "indexValue" | "index_value" => Ok(GeneratedField::IndexValue),
                            "divisor" => Ok(GeneratedField::Divisor),
                            "pairs" => Ok(GeneratedField::Pairs),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamExoticIndicesServiceResponsePrices;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamExoticIndicesServiceResponsePrices")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamExoticIndicesServiceResponsePrices, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut index_value__ = None;
                let mut divisor__ = None;
                let mut pairs__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::IndexValue => {
                            if index_value__.is_some() {
                                return Err(serde::de::Error::duplicate_field("indexValue"));
                            }
                            index_value__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Divisor => {
                            if divisor__.is_some() {
                                return Err(serde::de::Error::duplicate_field("divisor"));
                            }
                            divisor__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Pairs => {
                            if pairs__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pairs"));
                            }
                            pairs__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(StreamExoticIndicesServiceResponsePrices {
                    index_value: index_value__.unwrap_or_default(),
                    divisor: divisor__.unwrap_or_default(),
                    pairs: pairs__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamExoticIndicesServiceResponsePrices", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamExoticIndicesServiceResponseV1 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.commodity != 0 {
            len += 1;
        }
        if !self.index_code.is_empty() {
            len += 1;
        }
        if self.interval.is_some() {
            len += 1;
        }
        if !self.main_quote.is_empty() {
            len += 1;
        }
        if !self.compositions.is_empty() {
            len += 1;
        }
        if self.price.is_some() {
            len += 1;
        }
        if self.ts_event.is_some() {
            len += 1;
        }
        if self.ts_compute.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamExoticIndicesServiceResponseV1", len)?;
        if self.commodity != 0 {
            let v = StreamIndexCommodity::try_from(self.commodity)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.commodity)))?;
            struct_ser.serialize_field("commodity", &v)?;
        }
        if !self.index_code.is_empty() {
            struct_ser.serialize_field("indexCode", &self.index_code)?;
        }
        if let Some(v) = self.interval.as_ref() {
            struct_ser.serialize_field("interval", v)?;
        }
        if !self.main_quote.is_empty() {
            struct_ser.serialize_field("mainQuote", &self.main_quote)?;
        }
        if !self.compositions.is_empty() {
            struct_ser.serialize_field("compositions", &self.compositions)?;
        }
        if let Some(v) = self.price.as_ref() {
            struct_ser.serialize_field("price", v)?;
        }
        if let Some(v) = self.ts_event.as_ref() {
            struct_ser.serialize_field("tsEvent", v)?;
        }
        if let Some(v) = self.ts_compute.as_ref() {
            struct_ser.serialize_field("tsCompute", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamExoticIndicesServiceResponseV1 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "commodity",
            "index_code",
            "indexCode",
            "interval",
            "main_quote",
            "mainQuote",
            "compositions",
            "price",
            "ts_event",
            "tsEvent",
            "ts_compute",
            "tsCompute",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Commodity,
            IndexCode,
            Interval,
            MainQuote,
            Compositions,
            Price,
            TsEvent,
            TsCompute,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "commodity" => Ok(GeneratedField::Commodity),
                            "indexCode" | "index_code" => Ok(GeneratedField::IndexCode),
                            "interval" => Ok(GeneratedField::Interval),
                            "mainQuote" | "main_quote" => Ok(GeneratedField::MainQuote),
                            "compositions" => Ok(GeneratedField::Compositions),
                            "price" => Ok(GeneratedField::Price),
                            "tsEvent" | "ts_event" => Ok(GeneratedField::TsEvent),
                            "tsCompute" | "ts_compute" => Ok(GeneratedField::TsCompute),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamExoticIndicesServiceResponseV1;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamExoticIndicesServiceResponseV1")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamExoticIndicesServiceResponseV1, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut commodity__ = None;
                let mut index_code__ = None;
                let mut interval__ = None;
                let mut main_quote__ = None;
                let mut compositions__ = None;
                let mut price__ = None;
                let mut ts_event__ = None;
                let mut ts_compute__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Commodity => {
                            if commodity__.is_some() {
                                return Err(serde::de::Error::duplicate_field("commodity"));
                            }
                            commodity__ = Some(map_.next_value::<StreamIndexCommodity>()? as i32);
                        }
                        GeneratedField::IndexCode => {
                            if index_code__.is_some() {
                                return Err(serde::de::Error::duplicate_field("indexCode"));
                            }
                            index_code__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Interval => {
                            if interval__.is_some() {
                                return Err(serde::de::Error::duplicate_field("interval"));
                            }
                            interval__ = map_.next_value()?;
                        }
                        GeneratedField::MainQuote => {
                            if main_quote__.is_some() {
                                return Err(serde::de::Error::duplicate_field("mainQuote"));
                            }
                            main_quote__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Compositions => {
                            if compositions__.is_some() {
                                return Err(serde::de::Error::duplicate_field("compositions"));
                            }
                            compositions__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Price => {
                            if price__.is_some() {
                                return Err(serde::de::Error::duplicate_field("price"));
                            }
                            price__ = map_.next_value()?;
                        }
                        GeneratedField::TsEvent => {
                            if ts_event__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tsEvent"));
                            }
                            ts_event__ = map_.next_value()?;
                        }
                        GeneratedField::TsCompute => {
                            if ts_compute__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tsCompute"));
                            }
                            ts_compute__ = map_.next_value()?;
                        }
                    }
                }
                Ok(StreamExoticIndicesServiceResponseV1 {
                    commodity: commodity__.unwrap_or_default(),
                    index_code: index_code__.unwrap_or_default(),
                    interval: interval__,
                    main_quote: main_quote__.unwrap_or_default(),
                    compositions: compositions__.unwrap_or_default(),
                    price: price__,
                    ts_event: ts_event__,
                    ts_compute: ts_compute__,
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamExoticIndicesServiceResponseV1", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamForexIndexDetail {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.name.is_empty() {
            len += 1;
        }
        if self.price != 0. {
            len += 1;
        }
        if self.ts_event.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamForexIndexDetail", len)?;
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if self.price != 0. {
            struct_ser.serialize_field("price", &self.price)?;
        }
        if let Some(v) = self.ts_event.as_ref() {
            struct_ser.serialize_field("tsEvent", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamForexIndexDetail {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "name",
            "price",
            "ts_event",
            "tsEvent",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Name,
            Price,
            TsEvent,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "name" => Ok(GeneratedField::Name),
                            "price" => Ok(GeneratedField::Price),
                            "tsEvent" | "ts_event" => Ok(GeneratedField::TsEvent),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamForexIndexDetail;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamForexIndexDetail")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamForexIndexDetail, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut name__ = None;
                let mut price__ = None;
                let mut ts_event__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Price => {
                            if price__.is_some() {
                                return Err(serde::de::Error::duplicate_field("price"));
                            }
                            price__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::TsEvent => {
                            if ts_event__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tsEvent"));
                            }
                            ts_event__ = map_.next_value()?;
                        }
                    }
                }
                Ok(StreamForexIndexDetail {
                    name: name__.unwrap_or_default(),
                    price: price__.unwrap_or_default(),
                    ts_event: ts_event__,
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamForexIndexDetail", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamForexIndexPublic {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.name.is_empty() {
            len += 1;
        }
        if self.ts_event.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamForexIndexPublic", len)?;
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if let Some(v) = self.ts_event.as_ref() {
            struct_ser.serialize_field("tsEvent", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamForexIndexPublic {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "name",
            "ts_event",
            "tsEvent",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Name,
            TsEvent,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "name" => Ok(GeneratedField::Name),
                            "tsEvent" | "ts_event" => Ok(GeneratedField::TsEvent),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamForexIndexPublic;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamForexIndexPublic")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamForexIndexPublic, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut name__ = None;
                let mut ts_event__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TsEvent => {
                            if ts_event__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tsEvent"));
                            }
                            ts_event__ = map_.next_value()?;
                        }
                    }
                }
                Ok(StreamForexIndexPublic {
                    name: name__.unwrap_or_default(),
                    ts_event: ts_event__,
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamForexIndexPublic", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamForexIndexServiceResponseDetail {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.underlying.is_some() {
            len += 1;
        }
        if self.fxrate.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamForexIndexServiceResponseDetail", len)?;
        if let Some(v) = self.underlying.as_ref() {
            struct_ser.serialize_field("underlying", v)?;
        }
        if let Some(v) = self.fxrate.as_ref() {
            struct_ser.serialize_field("fxrate", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamForexIndexServiceResponseDetail {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "underlying",
            "fxrate",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Underlying,
            Fxrate,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "underlying" => Ok(GeneratedField::Underlying),
                            "fxrate" => Ok(GeneratedField::Fxrate),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamForexIndexServiceResponseDetail;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamForexIndexServiceResponseDetail")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamForexIndexServiceResponseDetail, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut underlying__ = None;
                let mut fxrate__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Underlying => {
                            if underlying__.is_some() {
                                return Err(serde::de::Error::duplicate_field("underlying"));
                            }
                            underlying__ = map_.next_value()?;
                        }
                        GeneratedField::Fxrate => {
                            if fxrate__.is_some() {
                                return Err(serde::de::Error::duplicate_field("fxrate"));
                            }
                            fxrate__ = map_.next_value()?;
                        }
                    }
                }
                Ok(StreamForexIndexServiceResponseDetail {
                    underlying: underlying__,
                    fxrate: fxrate__,
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamForexIndexServiceResponseDetail", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamForexIndexServiceResponsePublic {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.underlying.is_some() {
            len += 1;
        }
        if self.fxrate.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamForexIndexServiceResponsePublic", len)?;
        if let Some(v) = self.underlying.as_ref() {
            struct_ser.serialize_field("underlying", v)?;
        }
        if let Some(v) = self.fxrate.as_ref() {
            struct_ser.serialize_field("fxrate", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamForexIndexServiceResponsePublic {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "underlying",
            "fxrate",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Underlying,
            Fxrate,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "underlying" => Ok(GeneratedField::Underlying),
                            "fxrate" => Ok(GeneratedField::Fxrate),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamForexIndexServiceResponsePublic;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamForexIndexServiceResponsePublic")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamForexIndexServiceResponsePublic, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut underlying__ = None;
                let mut fxrate__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Underlying => {
                            if underlying__.is_some() {
                                return Err(serde::de::Error::duplicate_field("underlying"));
                            }
                            underlying__ = map_.next_value()?;
                        }
                        GeneratedField::Fxrate => {
                            if fxrate__.is_some() {
                                return Err(serde::de::Error::duplicate_field("fxrate"));
                            }
                            fxrate__ = map_.next_value()?;
                        }
                    }
                }
                Ok(StreamForexIndexServiceResponsePublic {
                    underlying: underlying__,
                    fxrate: fxrate__,
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamForexIndexServiceResponsePublic", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamIndexAggregatedObReplayRequestV1 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.feed_names.is_empty() {
            len += 1;
        }
        if self.interval.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamIndexAggregatedOBReplayRequestV1", len)?;
        if !self.feed_names.is_empty() {
            struct_ser.serialize_field("feedNames", &self.feed_names)?;
        }
        if let Some(v) = self.interval.as_ref() {
            struct_ser.serialize_field("interval", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamIndexAggregatedObReplayRequestV1 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "feed_names",
            "feedNames",
            "interval",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            FeedNames,
            Interval,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "feedNames" | "feed_names" => Ok(GeneratedField::FeedNames),
                            "interval" => Ok(GeneratedField::Interval),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamIndexAggregatedObReplayRequestV1;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamIndexAggregatedOBReplayRequestV1")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamIndexAggregatedObReplayRequestV1, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut feed_names__ = None;
                let mut interval__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::FeedNames => {
                            if feed_names__.is_some() {
                                return Err(serde::de::Error::duplicate_field("feedNames"));
                            }
                            feed_names__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Interval => {
                            if interval__.is_some() {
                                return Err(serde::de::Error::duplicate_field("interval"));
                            }
                            interval__ = map_.next_value()?;
                        }
                    }
                }
                Ok(StreamIndexAggregatedObReplayRequestV1 {
                    feed_names: feed_names__.unwrap_or_default(),
                    interval: interval__,
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamIndexAggregatedOBReplayRequestV1", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamIndexAggregatedObRequestV1 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.feed_names.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamIndexAggregatedOBRequestV1", len)?;
        if !self.feed_names.is_empty() {
            struct_ser.serialize_field("feedNames", &self.feed_names)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamIndexAggregatedObRequestV1 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "feed_names",
            "feedNames",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            FeedNames,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "feedNames" | "feed_names" => Ok(GeneratedField::FeedNames),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamIndexAggregatedObRequestV1;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamIndexAggregatedOBRequestV1")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamIndexAggregatedObRequestV1, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut feed_names__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::FeedNames => {
                            if feed_names__.is_some() {
                                return Err(serde::de::Error::duplicate_field("feedNames"));
                            }
                            feed_names__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(StreamIndexAggregatedObRequestV1 {
                    feed_names: feed_names__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamIndexAggregatedOBRequestV1", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamIndexAggregatedObResponseV1 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.feed_name.is_empty() {
            len += 1;
        }
        if !self.instrument_class.is_empty() {
            len += 1;
        }
        if !self.code.is_empty() {
            len += 1;
        }
        if !self.contributing_exchanges.is_empty() {
            len += 1;
        }
        if !self.asks.is_empty() {
            len += 1;
        }
        if !self.bids.is_empty() {
            len += 1;
        }
        if self.order_size_cap.is_some() {
            len += 1;
        }
        if self.capped {
            len += 1;
        }
        if self.uncrossed {
            len += 1;
        }
        if self.ts_event.is_some() {
            len += 1;
        }
        if !self.sequence_id.is_empty() {
            len += 1;
        }
        if self.max_depth_pct.is_some() {
            len += 1;
        }
        if self.update_type != 0 {
            len += 1;
        }
        if !self.sources.is_empty() {
            len += 1;
        }
        if self.spacing.is_some() {
            len += 1;
        }
        if !self.exchange_list.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamIndexAggregatedOBResponseV1", len)?;
        if !self.feed_name.is_empty() {
            struct_ser.serialize_field("feedName", &self.feed_name)?;
        }
        if !self.instrument_class.is_empty() {
            struct_ser.serialize_field("instrumentClass", &self.instrument_class)?;
        }
        if !self.code.is_empty() {
            struct_ser.serialize_field("code", &self.code)?;
        }
        if !self.contributing_exchanges.is_empty() {
            struct_ser.serialize_field("contributingExchanges", &self.contributing_exchanges)?;
        }
        if !self.asks.is_empty() {
            struct_ser.serialize_field("asks", &self.asks)?;
        }
        if !self.bids.is_empty() {
            struct_ser.serialize_field("bids", &self.bids)?;
        }
        if let Some(v) = self.order_size_cap.as_ref() {
            struct_ser.serialize_field("orderSizeCap", v)?;
        }
        if self.capped {
            struct_ser.serialize_field("capped", &self.capped)?;
        }
        if self.uncrossed {
            struct_ser.serialize_field("uncrossed", &self.uncrossed)?;
        }
        if let Some(v) = self.ts_event.as_ref() {
            struct_ser.serialize_field("tsEvent", v)?;
        }
        if !self.sequence_id.is_empty() {
            struct_ser.serialize_field("sequenceId", &self.sequence_id)?;
        }
        if let Some(v) = self.max_depth_pct.as_ref() {
            struct_ser.serialize_field("maxDepthPct", v)?;
        }
        if self.update_type != 0 {
            let v = StreamOrderBookL2UpdateType::try_from(self.update_type)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.update_type)))?;
            struct_ser.serialize_field("updateType", &v)?;
        }
        if !self.sources.is_empty() {
            struct_ser.serialize_field("sources", &self.sources)?;
        }
        if let Some(v) = self.spacing.as_ref() {
            struct_ser.serialize_field("spacing", v)?;
        }
        if !self.exchange_list.is_empty() {
            struct_ser.serialize_field("exchangeList", &self.exchange_list)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamIndexAggregatedObResponseV1 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "feed_name",
            "feedName",
            "instrument_class",
            "instrumentClass",
            "code",
            "contributing_exchanges",
            "contributingExchanges",
            "asks",
            "bids",
            "order_size_cap",
            "orderSizeCap",
            "capped",
            "uncrossed",
            "ts_event",
            "tsEvent",
            "sequence_id",
            "sequenceId",
            "max_depth_pct",
            "maxDepthPct",
            "update_type",
            "updateType",
            "sources",
            "spacing",
            "exchange_list",
            "exchangeList",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            FeedName,
            InstrumentClass,
            Code,
            ContributingExchanges,
            Asks,
            Bids,
            OrderSizeCap,
            Capped,
            Uncrossed,
            TsEvent,
            SequenceId,
            MaxDepthPct,
            UpdateType,
            Sources,
            Spacing,
            ExchangeList,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "feedName" | "feed_name" => Ok(GeneratedField::FeedName),
                            "instrumentClass" | "instrument_class" => Ok(GeneratedField::InstrumentClass),
                            "code" => Ok(GeneratedField::Code),
                            "contributingExchanges" | "contributing_exchanges" => Ok(GeneratedField::ContributingExchanges),
                            "asks" => Ok(GeneratedField::Asks),
                            "bids" => Ok(GeneratedField::Bids),
                            "orderSizeCap" | "order_size_cap" => Ok(GeneratedField::OrderSizeCap),
                            "capped" => Ok(GeneratedField::Capped),
                            "uncrossed" => Ok(GeneratedField::Uncrossed),
                            "tsEvent" | "ts_event" => Ok(GeneratedField::TsEvent),
                            "sequenceId" | "sequence_id" => Ok(GeneratedField::SequenceId),
                            "maxDepthPct" | "max_depth_pct" => Ok(GeneratedField::MaxDepthPct),
                            "updateType" | "update_type" => Ok(GeneratedField::UpdateType),
                            "sources" => Ok(GeneratedField::Sources),
                            "spacing" => Ok(GeneratedField::Spacing),
                            "exchangeList" | "exchange_list" => Ok(GeneratedField::ExchangeList),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamIndexAggregatedObResponseV1;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamIndexAggregatedOBResponseV1")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamIndexAggregatedObResponseV1, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut feed_name__ = None;
                let mut instrument_class__ = None;
                let mut code__ = None;
                let mut contributing_exchanges__ = None;
                let mut asks__ = None;
                let mut bids__ = None;
                let mut order_size_cap__ = None;
                let mut capped__ = None;
                let mut uncrossed__ = None;
                let mut ts_event__ = None;
                let mut sequence_id__ = None;
                let mut max_depth_pct__ = None;
                let mut update_type__ = None;
                let mut sources__ = None;
                let mut spacing__ = None;
                let mut exchange_list__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::FeedName => {
                            if feed_name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("feedName"));
                            }
                            feed_name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::InstrumentClass => {
                            if instrument_class__.is_some() {
                                return Err(serde::de::Error::duplicate_field("instrumentClass"));
                            }
                            instrument_class__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Code => {
                            if code__.is_some() {
                                return Err(serde::de::Error::duplicate_field("code"));
                            }
                            code__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ContributingExchanges => {
                            if contributing_exchanges__.is_some() {
                                return Err(serde::de::Error::duplicate_field("contributingExchanges"));
                            }
                            contributing_exchanges__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Asks => {
                            if asks__.is_some() {
                                return Err(serde::de::Error::duplicate_field("asks"));
                            }
                            asks__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Bids => {
                            if bids__.is_some() {
                                return Err(serde::de::Error::duplicate_field("bids"));
                            }
                            bids__ = Some(map_.next_value()?);
                        }
                        GeneratedField::OrderSizeCap => {
                            if order_size_cap__.is_some() {
                                return Err(serde::de::Error::duplicate_field("orderSizeCap"));
                            }
                            order_size_cap__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::Capped => {
                            if capped__.is_some() {
                                return Err(serde::de::Error::duplicate_field("capped"));
                            }
                            capped__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Uncrossed => {
                            if uncrossed__.is_some() {
                                return Err(serde::de::Error::duplicate_field("uncrossed"));
                            }
                            uncrossed__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TsEvent => {
                            if ts_event__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tsEvent"));
                            }
                            ts_event__ = map_.next_value()?;
                        }
                        GeneratedField::SequenceId => {
                            if sequence_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sequenceId"));
                            }
                            sequence_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::MaxDepthPct => {
                            if max_depth_pct__.is_some() {
                                return Err(serde::de::Error::duplicate_field("maxDepthPct"));
                            }
                            max_depth_pct__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::UpdateType => {
                            if update_type__.is_some() {
                                return Err(serde::de::Error::duplicate_field("updateType"));
                            }
                            update_type__ = Some(map_.next_value::<StreamOrderBookL2UpdateType>()? as i32);
                        }
                        GeneratedField::Sources => {
                            if sources__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sources"));
                            }
                            sources__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Spacing => {
                            if spacing__.is_some() {
                                return Err(serde::de::Error::duplicate_field("spacing"));
                            }
                            spacing__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::ExchangeList => {
                            if exchange_list__.is_some() {
                                return Err(serde::de::Error::duplicate_field("exchangeList"));
                            }
                            exchange_list__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(StreamIndexAggregatedObResponseV1 {
                    feed_name: feed_name__.unwrap_or_default(),
                    instrument_class: instrument_class__.unwrap_or_default(),
                    code: code__.unwrap_or_default(),
                    contributing_exchanges: contributing_exchanges__.unwrap_or_default(),
                    asks: asks__.unwrap_or_default(),
                    bids: bids__.unwrap_or_default(),
                    order_size_cap: order_size_cap__,
                    capped: capped__.unwrap_or_default(),
                    uncrossed: uncrossed__.unwrap_or_default(),
                    ts_event: ts_event__,
                    sequence_id: sequence_id__.unwrap_or_default(),
                    max_depth_pct: max_depth_pct__,
                    update_type: update_type__.unwrap_or_default(),
                    sources: sources__.unwrap_or_default(),
                    spacing: spacing__,
                    exchange_list: exchange_list__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamIndexAggregatedOBResponseV1", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamIndexCommodity {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::SicUnknown => "SIC_UNKNOWN",
            Self::SicRealTime => "SIC_REAL_TIME",
            Self::SicDailyFixing => "SIC_DAILY_FIXING",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for StreamIndexCommodity {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "SIC_UNKNOWN",
            "SIC_REAL_TIME",
            "SIC_DAILY_FIXING",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamIndexCommodity;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(formatter, "expected one of: {:?}", &FIELDS)
            }

            fn visit_i64<E>(self, v: i64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Signed(v), &self)
                    })
            }

            fn visit_u64<E>(self, v: u64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Unsigned(v), &self)
                    })
            }

            fn visit_str<E>(self, value: &str) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                match value {
                    "SIC_UNKNOWN" => Ok(StreamIndexCommodity::SicUnknown),
                    "SIC_REAL_TIME" => Ok(StreamIndexCommodity::SicRealTime),
                    "SIC_DAILY_FIXING" => Ok(StreamIndexCommodity::SicDailyFixing),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for StreamIndexForexRateServiceRequestV1 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.index_code.is_empty() {
            len += 1;
        }
        if self.interval.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamIndexForexRateServiceRequestV1", len)?;
        if !self.index_code.is_empty() {
            struct_ser.serialize_field("indexCode", &self.index_code)?;
        }
        if let Some(v) = self.interval.as_ref() {
            struct_ser.serialize_field("interval", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamIndexForexRateServiceRequestV1 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "index_code",
            "indexCode",
            "interval",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            IndexCode,
            Interval,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "indexCode" | "index_code" => Ok(GeneratedField::IndexCode),
                            "interval" => Ok(GeneratedField::Interval),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamIndexForexRateServiceRequestV1;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamIndexForexRateServiceRequestV1")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamIndexForexRateServiceRequestV1, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut index_code__ = None;
                let mut interval__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::IndexCode => {
                            if index_code__.is_some() {
                                return Err(serde::de::Error::duplicate_field("indexCode"));
                            }
                            index_code__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Interval => {
                            if interval__.is_some() {
                                return Err(serde::de::Error::duplicate_field("interval"));
                            }
                            interval__ = map_.next_value()?;
                        }
                    }
                }
                Ok(StreamIndexForexRateServiceRequestV1 {
                    index_code: index_code__.unwrap_or_default(),
                    interval: interval__,
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamIndexForexRateServiceRequestV1", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamIndexForexRateServiceResponseV1 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.index_code.is_empty() {
            len += 1;
        }
        if self.commodity != 0 {
            len += 1;
        }
        if self.interval.is_some() {
            len += 1;
        }
        if self.composition.is_some() {
            len += 1;
        }
        if self.price != 0. {
            len += 1;
        }
        if self.ts_event.is_some() {
            len += 1;
        }
        if self.detail.is_some() {
            len += 1;
        }
        if self.kaiko_status != 0 {
            len += 1;
        }
        if self.quarantine.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamIndexForexRateServiceResponseV1", len)?;
        if !self.index_code.is_empty() {
            struct_ser.serialize_field("indexCode", &self.index_code)?;
        }
        if self.commodity != 0 {
            let v = StreamIndexCommodity::try_from(self.commodity)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.commodity)))?;
            struct_ser.serialize_field("commodity", &v)?;
        }
        if let Some(v) = self.interval.as_ref() {
            struct_ser.serialize_field("interval", v)?;
        }
        if let Some(v) = self.composition.as_ref() {
            struct_ser.serialize_field("composition", v)?;
        }
        if self.price != 0. {
            struct_ser.serialize_field("price", &self.price)?;
        }
        if let Some(v) = self.ts_event.as_ref() {
            struct_ser.serialize_field("tsEvent", v)?;
        }
        if let Some(v) = self.detail.as_ref() {
            struct_ser.serialize_field("detail", v)?;
        }
        if self.kaiko_status != 0 {
            let v = KaikoStatus::try_from(self.kaiko_status)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.kaiko_status)))?;
            struct_ser.serialize_field("kaikoStatus", &v)?;
        }
        if let Some(v) = self.quarantine.as_ref() {
            struct_ser.serialize_field("quarantine", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamIndexForexRateServiceResponseV1 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "index_code",
            "indexCode",
            "commodity",
            "interval",
            "composition",
            "price",
            "ts_event",
            "tsEvent",
            "detail",
            "kaiko_status",
            "kaikoStatus",
            "quarantine",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            IndexCode,
            Commodity,
            Interval,
            Composition,
            Price,
            TsEvent,
            Detail,
            KaikoStatus,
            Quarantine,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "indexCode" | "index_code" => Ok(GeneratedField::IndexCode),
                            "commodity" => Ok(GeneratedField::Commodity),
                            "interval" => Ok(GeneratedField::Interval),
                            "composition" => Ok(GeneratedField::Composition),
                            "price" => Ok(GeneratedField::Price),
                            "tsEvent" | "ts_event" => Ok(GeneratedField::TsEvent),
                            "detail" => Ok(GeneratedField::Detail),
                            "kaikoStatus" | "kaiko_status" => Ok(GeneratedField::KaikoStatus),
                            "quarantine" => Ok(GeneratedField::Quarantine),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamIndexForexRateServiceResponseV1;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamIndexForexRateServiceResponseV1")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamIndexForexRateServiceResponseV1, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut index_code__ = None;
                let mut commodity__ = None;
                let mut interval__ = None;
                let mut composition__ = None;
                let mut price__ = None;
                let mut ts_event__ = None;
                let mut detail__ = None;
                let mut kaiko_status__ = None;
                let mut quarantine__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::IndexCode => {
                            if index_code__.is_some() {
                                return Err(serde::de::Error::duplicate_field("indexCode"));
                            }
                            index_code__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Commodity => {
                            if commodity__.is_some() {
                                return Err(serde::de::Error::duplicate_field("commodity"));
                            }
                            commodity__ = Some(map_.next_value::<StreamIndexCommodity>()? as i32);
                        }
                        GeneratedField::Interval => {
                            if interval__.is_some() {
                                return Err(serde::de::Error::duplicate_field("interval"));
                            }
                            interval__ = map_.next_value()?;
                        }
                        GeneratedField::Composition => {
                            if composition__.is_some() {
                                return Err(serde::de::Error::duplicate_field("composition"));
                            }
                            composition__ = map_.next_value()?;
                        }
                        GeneratedField::Price => {
                            if price__.is_some() {
                                return Err(serde::de::Error::duplicate_field("price"));
                            }
                            price__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::TsEvent => {
                            if ts_event__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tsEvent"));
                            }
                            ts_event__ = map_.next_value()?;
                        }
                        GeneratedField::Detail => {
                            if detail__.is_some() {
                                return Err(serde::de::Error::duplicate_field("detail"));
                            }
                            detail__ = map_.next_value()?;
                        }
                        GeneratedField::KaikoStatus => {
                            if kaiko_status__.is_some() {
                                return Err(serde::de::Error::duplicate_field("kaikoStatus"));
                            }
                            kaiko_status__ = Some(map_.next_value::<KaikoStatus>()? as i32);
                        }
                        GeneratedField::Quarantine => {
                            if quarantine__.is_some() {
                                return Err(serde::de::Error::duplicate_field("quarantine"));
                            }
                            quarantine__ = map_.next_value()?;
                        }
                    }
                }
                Ok(StreamIndexForexRateServiceResponseV1 {
                    index_code: index_code__.unwrap_or_default(),
                    commodity: commodity__.unwrap_or_default(),
                    interval: interval__,
                    composition: composition__,
                    price: price__.unwrap_or_default(),
                    ts_event: ts_event__,
                    detail: detail__,
                    kaiko_status: kaiko_status__.unwrap_or_default(),
                    quarantine: quarantine__,
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamIndexForexRateServiceResponseV1", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamIndexMultiAssetsServiceRequestV1 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.index_code.is_empty() {
            len += 1;
        }
        if !self.commodities.is_empty() {
            len += 1;
        }
        if self.interval.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamIndexMultiAssetsServiceRequestV1", len)?;
        if !self.index_code.is_empty() {
            struct_ser.serialize_field("indexCode", &self.index_code)?;
        }
        if !self.commodities.is_empty() {
            let v = self.commodities.iter().cloned().map(|v| {
                StreamIndexCommodity::try_from(v)
                    .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", v)))
                }).collect::<std::result::Result<Vec<_>, _>>()?;
            struct_ser.serialize_field("commodities", &v)?;
        }
        if let Some(v) = self.interval.as_ref() {
            struct_ser.serialize_field("interval", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamIndexMultiAssetsServiceRequestV1 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "index_code",
            "indexCode",
            "commodities",
            "interval",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            IndexCode,
            Commodities,
            Interval,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "indexCode" | "index_code" => Ok(GeneratedField::IndexCode),
                            "commodities" => Ok(GeneratedField::Commodities),
                            "interval" => Ok(GeneratedField::Interval),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamIndexMultiAssetsServiceRequestV1;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamIndexMultiAssetsServiceRequestV1")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamIndexMultiAssetsServiceRequestV1, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut index_code__ = None;
                let mut commodities__ = None;
                let mut interval__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::IndexCode => {
                            if index_code__.is_some() {
                                return Err(serde::de::Error::duplicate_field("indexCode"));
                            }
                            index_code__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Commodities => {
                            if commodities__.is_some() {
                                return Err(serde::de::Error::duplicate_field("commodities"));
                            }
                            commodities__ = Some(map_.next_value::<Vec<StreamIndexCommodity>>()?.into_iter().map(|x| x as i32).collect());
                        }
                        GeneratedField::Interval => {
                            if interval__.is_some() {
                                return Err(serde::de::Error::duplicate_field("interval"));
                            }
                            interval__ = map_.next_value()?;
                        }
                    }
                }
                Ok(StreamIndexMultiAssetsServiceRequestV1 {
                    index_code: index_code__.unwrap_or_default(),
                    commodities: commodities__.unwrap_or_default(),
                    interval: interval__,
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamIndexMultiAssetsServiceRequestV1", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamIndexMultiAssetsServiceResponseComposition {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.underlying_instrument.is_empty() {
            len += 1;
        }
        if !self.base.is_empty() {
            len += 1;
        }
        if !self.quote.is_empty() {
            len += 1;
        }
        if !self.exchanges.is_empty() {
            len += 1;
        }
        if self.instrument_interval.is_some() {
            len += 1;
        }
        if !self.currency_conversion.is_empty() {
            len += 1;
        }
        if self.ts_event.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamIndexMultiAssetsServiceResponseComposition", len)?;
        if !self.underlying_instrument.is_empty() {
            struct_ser.serialize_field("underlyingInstrument", &self.underlying_instrument)?;
        }
        if !self.base.is_empty() {
            struct_ser.serialize_field("base", &self.base)?;
        }
        if !self.quote.is_empty() {
            struct_ser.serialize_field("quote", &self.quote)?;
        }
        if !self.exchanges.is_empty() {
            struct_ser.serialize_field("exchanges", &self.exchanges)?;
        }
        if let Some(v) = self.instrument_interval.as_ref() {
            struct_ser.serialize_field("instrumentInterval", v)?;
        }
        if !self.currency_conversion.is_empty() {
            struct_ser.serialize_field("currencyConversion", &self.currency_conversion)?;
        }
        if let Some(v) = self.ts_event.as_ref() {
            struct_ser.serialize_field("tsEvent", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamIndexMultiAssetsServiceResponseComposition {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "underlying_instrument",
            "underlyingInstrument",
            "base",
            "quote",
            "exchanges",
            "instrument_interval",
            "instrumentInterval",
            "currency_conversion",
            "currencyConversion",
            "ts_event",
            "tsEvent",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            UnderlyingInstrument,
            Base,
            Quote,
            Exchanges,
            InstrumentInterval,
            CurrencyConversion,
            TsEvent,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "underlyingInstrument" | "underlying_instrument" => Ok(GeneratedField::UnderlyingInstrument),
                            "base" => Ok(GeneratedField::Base),
                            "quote" => Ok(GeneratedField::Quote),
                            "exchanges" => Ok(GeneratedField::Exchanges),
                            "instrumentInterval" | "instrument_interval" => Ok(GeneratedField::InstrumentInterval),
                            "currencyConversion" | "currency_conversion" => Ok(GeneratedField::CurrencyConversion),
                            "tsEvent" | "ts_event" => Ok(GeneratedField::TsEvent),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamIndexMultiAssetsServiceResponseComposition;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamIndexMultiAssetsServiceResponseComposition")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamIndexMultiAssetsServiceResponseComposition, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut underlying_instrument__ = None;
                let mut base__ = None;
                let mut quote__ = None;
                let mut exchanges__ = None;
                let mut instrument_interval__ = None;
                let mut currency_conversion__ = None;
                let mut ts_event__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::UnderlyingInstrument => {
                            if underlying_instrument__.is_some() {
                                return Err(serde::de::Error::duplicate_field("underlyingInstrument"));
                            }
                            underlying_instrument__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Base => {
                            if base__.is_some() {
                                return Err(serde::de::Error::duplicate_field("base"));
                            }
                            base__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Quote => {
                            if quote__.is_some() {
                                return Err(serde::de::Error::duplicate_field("quote"));
                            }
                            quote__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Exchanges => {
                            if exchanges__.is_some() {
                                return Err(serde::de::Error::duplicate_field("exchanges"));
                            }
                            exchanges__ = Some(map_.next_value()?);
                        }
                        GeneratedField::InstrumentInterval => {
                            if instrument_interval__.is_some() {
                                return Err(serde::de::Error::duplicate_field("instrumentInterval"));
                            }
                            instrument_interval__ = map_.next_value()?;
                        }
                        GeneratedField::CurrencyConversion => {
                            if currency_conversion__.is_some() {
                                return Err(serde::de::Error::duplicate_field("currencyConversion"));
                            }
                            currency_conversion__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TsEvent => {
                            if ts_event__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tsEvent"));
                            }
                            ts_event__ = map_.next_value()?;
                        }
                    }
                }
                Ok(StreamIndexMultiAssetsServiceResponseComposition {
                    underlying_instrument: underlying_instrument__.unwrap_or_default(),
                    base: base__.unwrap_or_default(),
                    quote: quote__.unwrap_or_default(),
                    exchanges: exchanges__.unwrap_or_default(),
                    instrument_interval: instrument_interval__,
                    currency_conversion: currency_conversion__.unwrap_or_default(),
                    ts_event: ts_event__,
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamIndexMultiAssetsServiceResponseComposition", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamIndexMultiAssetsServiceResponsePair {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.underlying_instrument.is_empty() {
            len += 1;
        }
        if self.underlying_price.is_some() {
            len += 1;
        }
        if self.weighting_factor != 0. {
            len += 1;
        }
        if self.capping_factor != 0. {
            len += 1;
        }
        if self.currency_conversion_factor != 0. {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamIndexMultiAssetsServiceResponsePair", len)?;
        if !self.underlying_instrument.is_empty() {
            struct_ser.serialize_field("underlyingInstrument", &self.underlying_instrument)?;
        }
        if let Some(v) = self.underlying_price.as_ref() {
            struct_ser.serialize_field("underlyingPrice", v)?;
        }
        if self.weighting_factor != 0. {
            struct_ser.serialize_field("weightingFactor", &self.weighting_factor)?;
        }
        if self.capping_factor != 0. {
            struct_ser.serialize_field("cappingFactor", &self.capping_factor)?;
        }
        if self.currency_conversion_factor != 0. {
            struct_ser.serialize_field("currencyConversionFactor", &self.currency_conversion_factor)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamIndexMultiAssetsServiceResponsePair {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "underlying_instrument",
            "underlyingInstrument",
            "underlying_price",
            "underlyingPrice",
            "weighting_factor",
            "weightingFactor",
            "capping_factor",
            "cappingFactor",
            "currency_conversion_factor",
            "currencyConversionFactor",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            UnderlyingInstrument,
            UnderlyingPrice,
            WeightingFactor,
            CappingFactor,
            CurrencyConversionFactor,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "underlyingInstrument" | "underlying_instrument" => Ok(GeneratedField::UnderlyingInstrument),
                            "underlyingPrice" | "underlying_price" => Ok(GeneratedField::UnderlyingPrice),
                            "weightingFactor" | "weighting_factor" => Ok(GeneratedField::WeightingFactor),
                            "cappingFactor" | "capping_factor" => Ok(GeneratedField::CappingFactor),
                            "currencyConversionFactor" | "currency_conversion_factor" => Ok(GeneratedField::CurrencyConversionFactor),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamIndexMultiAssetsServiceResponsePair;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamIndexMultiAssetsServiceResponsePair")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamIndexMultiAssetsServiceResponsePair, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut underlying_instrument__ = None;
                let mut underlying_price__ = None;
                let mut weighting_factor__ = None;
                let mut capping_factor__ = None;
                let mut currency_conversion_factor__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::UnderlyingInstrument => {
                            if underlying_instrument__.is_some() {
                                return Err(serde::de::Error::duplicate_field("underlyingInstrument"));
                            }
                            underlying_instrument__ = Some(map_.next_value()?);
                        }
                        GeneratedField::UnderlyingPrice => {
                            if underlying_price__.is_some() {
                                return Err(serde::de::Error::duplicate_field("underlyingPrice"));
                            }
                            underlying_price__ = map_.next_value()?;
                        }
                        GeneratedField::WeightingFactor => {
                            if weighting_factor__.is_some() {
                                return Err(serde::de::Error::duplicate_field("weightingFactor"));
                            }
                            weighting_factor__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::CappingFactor => {
                            if capping_factor__.is_some() {
                                return Err(serde::de::Error::duplicate_field("cappingFactor"));
                            }
                            capping_factor__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::CurrencyConversionFactor => {
                            if currency_conversion_factor__.is_some() {
                                return Err(serde::de::Error::duplicate_field("currencyConversionFactor"));
                            }
                            currency_conversion_factor__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                    }
                }
                Ok(StreamIndexMultiAssetsServiceResponsePair {
                    underlying_instrument: underlying_instrument__.unwrap_or_default(),
                    underlying_price: underlying_price__,
                    weighting_factor: weighting_factor__.unwrap_or_default(),
                    capping_factor: capping_factor__.unwrap_or_default(),
                    currency_conversion_factor: currency_conversion_factor__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamIndexMultiAssetsServiceResponsePair", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamIndexMultiAssetsServiceResponsePrices {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.index_value != 0. {
            len += 1;
        }
        if self.divisor != 0. {
            len += 1;
        }
        if !self.pairs.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamIndexMultiAssetsServiceResponsePrices", len)?;
        if self.index_value != 0. {
            struct_ser.serialize_field("indexValue", &self.index_value)?;
        }
        if self.divisor != 0. {
            struct_ser.serialize_field("divisor", &self.divisor)?;
        }
        if !self.pairs.is_empty() {
            struct_ser.serialize_field("pairs", &self.pairs)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamIndexMultiAssetsServiceResponsePrices {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "index_value",
            "indexValue",
            "divisor",
            "pairs",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            IndexValue,
            Divisor,
            Pairs,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "indexValue" | "index_value" => Ok(GeneratedField::IndexValue),
                            "divisor" => Ok(GeneratedField::Divisor),
                            "pairs" => Ok(GeneratedField::Pairs),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamIndexMultiAssetsServiceResponsePrices;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamIndexMultiAssetsServiceResponsePrices")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamIndexMultiAssetsServiceResponsePrices, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut index_value__ = None;
                let mut divisor__ = None;
                let mut pairs__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::IndexValue => {
                            if index_value__.is_some() {
                                return Err(serde::de::Error::duplicate_field("indexValue"));
                            }
                            index_value__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Divisor => {
                            if divisor__.is_some() {
                                return Err(serde::de::Error::duplicate_field("divisor"));
                            }
                            divisor__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Pairs => {
                            if pairs__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pairs"));
                            }
                            pairs__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(StreamIndexMultiAssetsServiceResponsePrices {
                    index_value: index_value__.unwrap_or_default(),
                    divisor: divisor__.unwrap_or_default(),
                    pairs: pairs__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamIndexMultiAssetsServiceResponsePrices", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamIndexMultiAssetsServiceResponseV1 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.commodity != 0 {
            len += 1;
        }
        if !self.index_code.is_empty() {
            len += 1;
        }
        if self.interval.is_some() {
            len += 1;
        }
        if !self.main_quote.is_empty() {
            len += 1;
        }
        if !self.compositions.is_empty() {
            len += 1;
        }
        if self.price.is_some() {
            len += 1;
        }
        if self.ts_event.is_some() {
            len += 1;
        }
        if self.ts_compute.is_some() {
            len += 1;
        }
        if self.restatement_status.is_some() {
            len += 1;
        }
        if self.correction_id.is_some() {
            len += 1;
        }
        if self.initial_publication_ts.is_some() {
            len += 1;
        }
        if self.incident_id.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamIndexMultiAssetsServiceResponseV1", len)?;
        if self.commodity != 0 {
            let v = StreamIndexCommodity::try_from(self.commodity)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.commodity)))?;
            struct_ser.serialize_field("commodity", &v)?;
        }
        if !self.index_code.is_empty() {
            struct_ser.serialize_field("indexCode", &self.index_code)?;
        }
        if let Some(v) = self.interval.as_ref() {
            struct_ser.serialize_field("interval", v)?;
        }
        if !self.main_quote.is_empty() {
            struct_ser.serialize_field("mainQuote", &self.main_quote)?;
        }
        if !self.compositions.is_empty() {
            struct_ser.serialize_field("compositions", &self.compositions)?;
        }
        if let Some(v) = self.price.as_ref() {
            struct_ser.serialize_field("price", v)?;
        }
        if let Some(v) = self.ts_event.as_ref() {
            struct_ser.serialize_field("tsEvent", v)?;
        }
        if let Some(v) = self.ts_compute.as_ref() {
            struct_ser.serialize_field("tsCompute", v)?;
        }
        if let Some(v) = self.restatement_status.as_ref() {
            struct_ser.serialize_field("restatementStatus", v)?;
        }
        if let Some(v) = self.correction_id.as_ref() {
            struct_ser.serialize_field("correctionId", v)?;
        }
        if let Some(v) = self.initial_publication_ts.as_ref() {
            struct_ser.serialize_field("initialPublicationTs", v)?;
        }
        if let Some(v) = self.incident_id.as_ref() {
            struct_ser.serialize_field("incidentId", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamIndexMultiAssetsServiceResponseV1 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "commodity",
            "index_code",
            "indexCode",
            "interval",
            "main_quote",
            "mainQuote",
            "compositions",
            "price",
            "ts_event",
            "tsEvent",
            "ts_compute",
            "tsCompute",
            "restatement_status",
            "restatementStatus",
            "correction_id",
            "correctionId",
            "initial_publication_ts",
            "initialPublicationTs",
            "incident_id",
            "incidentId",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Commodity,
            IndexCode,
            Interval,
            MainQuote,
            Compositions,
            Price,
            TsEvent,
            TsCompute,
            RestatementStatus,
            CorrectionId,
            InitialPublicationTs,
            IncidentId,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "commodity" => Ok(GeneratedField::Commodity),
                            "indexCode" | "index_code" => Ok(GeneratedField::IndexCode),
                            "interval" => Ok(GeneratedField::Interval),
                            "mainQuote" | "main_quote" => Ok(GeneratedField::MainQuote),
                            "compositions" => Ok(GeneratedField::Compositions),
                            "price" => Ok(GeneratedField::Price),
                            "tsEvent" | "ts_event" => Ok(GeneratedField::TsEvent),
                            "tsCompute" | "ts_compute" => Ok(GeneratedField::TsCompute),
                            "restatementStatus" | "restatement_status" => Ok(GeneratedField::RestatementStatus),
                            "correctionId" | "correction_id" => Ok(GeneratedField::CorrectionId),
                            "initialPublicationTs" | "initial_publication_ts" => Ok(GeneratedField::InitialPublicationTs),
                            "incidentId" | "incident_id" => Ok(GeneratedField::IncidentId),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamIndexMultiAssetsServiceResponseV1;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamIndexMultiAssetsServiceResponseV1")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamIndexMultiAssetsServiceResponseV1, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut commodity__ = None;
                let mut index_code__ = None;
                let mut interval__ = None;
                let mut main_quote__ = None;
                let mut compositions__ = None;
                let mut price__ = None;
                let mut ts_event__ = None;
                let mut ts_compute__ = None;
                let mut restatement_status__ = None;
                let mut correction_id__ = None;
                let mut initial_publication_ts__ = None;
                let mut incident_id__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Commodity => {
                            if commodity__.is_some() {
                                return Err(serde::de::Error::duplicate_field("commodity"));
                            }
                            commodity__ = Some(map_.next_value::<StreamIndexCommodity>()? as i32);
                        }
                        GeneratedField::IndexCode => {
                            if index_code__.is_some() {
                                return Err(serde::de::Error::duplicate_field("indexCode"));
                            }
                            index_code__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Interval => {
                            if interval__.is_some() {
                                return Err(serde::de::Error::duplicate_field("interval"));
                            }
                            interval__ = map_.next_value()?;
                        }
                        GeneratedField::MainQuote => {
                            if main_quote__.is_some() {
                                return Err(serde::de::Error::duplicate_field("mainQuote"));
                            }
                            main_quote__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Compositions => {
                            if compositions__.is_some() {
                                return Err(serde::de::Error::duplicate_field("compositions"));
                            }
                            compositions__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Price => {
                            if price__.is_some() {
                                return Err(serde::de::Error::duplicate_field("price"));
                            }
                            price__ = map_.next_value()?;
                        }
                        GeneratedField::TsEvent => {
                            if ts_event__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tsEvent"));
                            }
                            ts_event__ = map_.next_value()?;
                        }
                        GeneratedField::TsCompute => {
                            if ts_compute__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tsCompute"));
                            }
                            ts_compute__ = map_.next_value()?;
                        }
                        GeneratedField::RestatementStatus => {
                            if restatement_status__.is_some() {
                                return Err(serde::de::Error::duplicate_field("restatementStatus"));
                            }
                            restatement_status__ = map_.next_value()?;
                        }
                        GeneratedField::CorrectionId => {
                            if correction_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("correctionId"));
                            }
                            correction_id__ = map_.next_value()?;
                        }
                        GeneratedField::InitialPublicationTs => {
                            if initial_publication_ts__.is_some() {
                                return Err(serde::de::Error::duplicate_field("initialPublicationTs"));
                            }
                            initial_publication_ts__ = map_.next_value()?;
                        }
                        GeneratedField::IncidentId => {
                            if incident_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("incidentId"));
                            }
                            incident_id__ = map_.next_value()?;
                        }
                    }
                }
                Ok(StreamIndexMultiAssetsServiceResponseV1 {
                    commodity: commodity__.unwrap_or_default(),
                    index_code: index_code__.unwrap_or_default(),
                    interval: interval__,
                    main_quote: main_quote__.unwrap_or_default(),
                    compositions: compositions__.unwrap_or_default(),
                    price: price__,
                    ts_event: ts_event__,
                    ts_compute: ts_compute__,
                    restatement_status: restatement_status__,
                    correction_id: correction_id__,
                    initial_publication_ts: initial_publication_ts__,
                    incident_id: incident_id__,
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamIndexMultiAssetsServiceResponseV1", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamIndexObRateReplayRequestV1 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.index_codes.is_empty() {
            len += 1;
        }
        if self.interval.is_some() {
            len += 1;
        }
        if self.detail {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamIndexOBRateReplayRequestV1", len)?;
        if !self.index_codes.is_empty() {
            struct_ser.serialize_field("indexCodes", &self.index_codes)?;
        }
        if let Some(v) = self.interval.as_ref() {
            struct_ser.serialize_field("interval", v)?;
        }
        if self.detail {
            struct_ser.serialize_field("detail", &self.detail)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamIndexObRateReplayRequestV1 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "index_codes",
            "indexCodes",
            "interval",
            "detail",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            IndexCodes,
            Interval,
            Detail,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "indexCodes" | "index_codes" => Ok(GeneratedField::IndexCodes),
                            "interval" => Ok(GeneratedField::Interval),
                            "detail" => Ok(GeneratedField::Detail),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamIndexObRateReplayRequestV1;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamIndexOBRateReplayRequestV1")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamIndexObRateReplayRequestV1, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut index_codes__ = None;
                let mut interval__ = None;
                let mut detail__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::IndexCodes => {
                            if index_codes__.is_some() {
                                return Err(serde::de::Error::duplicate_field("indexCodes"));
                            }
                            index_codes__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Interval => {
                            if interval__.is_some() {
                                return Err(serde::de::Error::duplicate_field("interval"));
                            }
                            interval__ = map_.next_value()?;
                        }
                        GeneratedField::Detail => {
                            if detail__.is_some() {
                                return Err(serde::de::Error::duplicate_field("detail"));
                            }
                            detail__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(StreamIndexObRateReplayRequestV1 {
                    index_codes: index_codes__.unwrap_or_default(),
                    interval: interval__,
                    detail: detail__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamIndexOBRateReplayRequestV1", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamIndexObRateRequestV1 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.index_codes.is_empty() {
            len += 1;
        }
        if self.detail {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamIndexOBRateRequestV1", len)?;
        if !self.index_codes.is_empty() {
            struct_ser.serialize_field("indexCodes", &self.index_codes)?;
        }
        if self.detail {
            struct_ser.serialize_field("detail", &self.detail)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamIndexObRateRequestV1 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "index_codes",
            "indexCodes",
            "detail",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            IndexCodes,
            Detail,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "indexCodes" | "index_codes" => Ok(GeneratedField::IndexCodes),
                            "detail" => Ok(GeneratedField::Detail),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamIndexObRateRequestV1;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamIndexOBRateRequestV1")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamIndexObRateRequestV1, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut index_codes__ = None;
                let mut detail__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::IndexCodes => {
                            if index_codes__.is_some() {
                                return Err(serde::de::Error::duplicate_field("indexCodes"));
                            }
                            index_codes__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Detail => {
                            if detail__.is_some() {
                                return Err(serde::de::Error::duplicate_field("detail"));
                            }
                            detail__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(StreamIndexObRateRequestV1 {
                    index_codes: index_codes__.unwrap_or_default(),
                    detail: detail__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamIndexOBRateRequestV1", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamIndexObRateResponseV1 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.index_name.is_empty() {
            len += 1;
        }
        if !self.pair.is_empty() {
            len += 1;
        }
        if !self.instrument_class.is_empty() {
            len += 1;
        }
        if !self.source_feed.is_empty() {
            len += 1;
        }
        if !self.exchange_list.is_empty() {
            len += 1;
        }
        if !self.contributing_exchanges.is_empty() {
            len += 1;
        }
        if self.ob_timestamp.is_some() {
            len += 1;
        }
        if self.timestamp.is_some() {
            len += 1;
        }
        if self.price.is_some() {
            len += 1;
        }
        if self.detail.is_some() {
            len += 1;
        }
        if self.ts_event.is_some() {
            len += 1;
        }
        if !self.sequence_id.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamIndexOBRateResponseV1", len)?;
        if !self.index_name.is_empty() {
            struct_ser.serialize_field("indexName", &self.index_name)?;
        }
        if !self.pair.is_empty() {
            struct_ser.serialize_field("pair", &self.pair)?;
        }
        if !self.instrument_class.is_empty() {
            struct_ser.serialize_field("instrumentClass", &self.instrument_class)?;
        }
        if !self.source_feed.is_empty() {
            struct_ser.serialize_field("sourceFeed", &self.source_feed)?;
        }
        if !self.exchange_list.is_empty() {
            struct_ser.serialize_field("exchangeList", &self.exchange_list)?;
        }
        if !self.contributing_exchanges.is_empty() {
            struct_ser.serialize_field("contributingExchanges", &self.contributing_exchanges)?;
        }
        if let Some(v) = self.ob_timestamp.as_ref() {
            struct_ser.serialize_field("obTimestamp", v)?;
        }
        if let Some(v) = self.timestamp.as_ref() {
            struct_ser.serialize_field("timestamp", v)?;
        }
        if let Some(v) = self.price.as_ref() {
            struct_ser.serialize_field("price", v)?;
        }
        if let Some(v) = self.detail.as_ref() {
            struct_ser.serialize_field("detail", v)?;
        }
        if let Some(v) = self.ts_event.as_ref() {
            struct_ser.serialize_field("tsEvent", v)?;
        }
        if !self.sequence_id.is_empty() {
            struct_ser.serialize_field("sequenceId", &self.sequence_id)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamIndexObRateResponseV1 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "index_name",
            "indexName",
            "pair",
            "instrument_class",
            "instrumentClass",
            "source_feed",
            "sourceFeed",
            "exchange_list",
            "exchangeList",
            "contributing_exchanges",
            "contributingExchanges",
            "ob_timestamp",
            "obTimestamp",
            "timestamp",
            "price",
            "detail",
            "ts_event",
            "tsEvent",
            "sequence_id",
            "sequenceId",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            IndexName,
            Pair,
            InstrumentClass,
            SourceFeed,
            ExchangeList,
            ContributingExchanges,
            ObTimestamp,
            Timestamp,
            Price,
            Detail,
            TsEvent,
            SequenceId,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "indexName" | "index_name" => Ok(GeneratedField::IndexName),
                            "pair" => Ok(GeneratedField::Pair),
                            "instrumentClass" | "instrument_class" => Ok(GeneratedField::InstrumentClass),
                            "sourceFeed" | "source_feed" => Ok(GeneratedField::SourceFeed),
                            "exchangeList" | "exchange_list" => Ok(GeneratedField::ExchangeList),
                            "contributingExchanges" | "contributing_exchanges" => Ok(GeneratedField::ContributingExchanges),
                            "obTimestamp" | "ob_timestamp" => Ok(GeneratedField::ObTimestamp),
                            "timestamp" => Ok(GeneratedField::Timestamp),
                            "price" => Ok(GeneratedField::Price),
                            "detail" => Ok(GeneratedField::Detail),
                            "tsEvent" | "ts_event" => Ok(GeneratedField::TsEvent),
                            "sequenceId" | "sequence_id" => Ok(GeneratedField::SequenceId),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamIndexObRateResponseV1;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamIndexOBRateResponseV1")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamIndexObRateResponseV1, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut index_name__ = None;
                let mut pair__ = None;
                let mut instrument_class__ = None;
                let mut source_feed__ = None;
                let mut exchange_list__ = None;
                let mut contributing_exchanges__ = None;
                let mut ob_timestamp__ = None;
                let mut timestamp__ = None;
                let mut price__ = None;
                let mut detail__ = None;
                let mut ts_event__ = None;
                let mut sequence_id__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::IndexName => {
                            if index_name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("indexName"));
                            }
                            index_name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Pair => {
                            if pair__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pair"));
                            }
                            pair__ = Some(map_.next_value()?);
                        }
                        GeneratedField::InstrumentClass => {
                            if instrument_class__.is_some() {
                                return Err(serde::de::Error::duplicate_field("instrumentClass"));
                            }
                            instrument_class__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SourceFeed => {
                            if source_feed__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sourceFeed"));
                            }
                            source_feed__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ExchangeList => {
                            if exchange_list__.is_some() {
                                return Err(serde::de::Error::duplicate_field("exchangeList"));
                            }
                            exchange_list__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ContributingExchanges => {
                            if contributing_exchanges__.is_some() {
                                return Err(serde::de::Error::duplicate_field("contributingExchanges"));
                            }
                            contributing_exchanges__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ObTimestamp => {
                            if ob_timestamp__.is_some() {
                                return Err(serde::de::Error::duplicate_field("obTimestamp"));
                            }
                            ob_timestamp__ = map_.next_value()?;
                        }
                        GeneratedField::Timestamp => {
                            if timestamp__.is_some() {
                                return Err(serde::de::Error::duplicate_field("timestamp"));
                            }
                            timestamp__ = map_.next_value()?;
                        }
                        GeneratedField::Price => {
                            if price__.is_some() {
                                return Err(serde::de::Error::duplicate_field("price"));
                            }
                            price__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::Detail => {
                            if detail__.is_some() {
                                return Err(serde::de::Error::duplicate_field("detail"));
                            }
                            detail__ = map_.next_value()?;
                        }
                        GeneratedField::TsEvent => {
                            if ts_event__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tsEvent"));
                            }
                            ts_event__ = map_.next_value()?;
                        }
                        GeneratedField::SequenceId => {
                            if sequence_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sequenceId"));
                            }
                            sequence_id__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(StreamIndexObRateResponseV1 {
                    index_name: index_name__.unwrap_or_default(),
                    pair: pair__.unwrap_or_default(),
                    instrument_class: instrument_class__.unwrap_or_default(),
                    source_feed: source_feed__.unwrap_or_default(),
                    exchange_list: exchange_list__.unwrap_or_default(),
                    contributing_exchanges: contributing_exchanges__.unwrap_or_default(),
                    ob_timestamp: ob_timestamp__,
                    timestamp: timestamp__,
                    price: price__,
                    detail: detail__,
                    ts_event: ts_event__,
                    sequence_id: sequence_id__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamIndexOBRateResponseV1", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamIndexServiceLastMicroPrice {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.price != 0. {
            len += 1;
        }
        if self.last_trade_time.is_some() {
            len += 1;
        }
        if self.volume != 0. {
            len += 1;
        }
        if !self.exchange.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamIndexServiceLastMicroPrice", len)?;
        if self.price != 0. {
            struct_ser.serialize_field("price", &self.price)?;
        }
        if let Some(v) = self.last_trade_time.as_ref() {
            struct_ser.serialize_field("lastTradeTime", v)?;
        }
        if self.volume != 0. {
            struct_ser.serialize_field("volume", &self.volume)?;
        }
        if !self.exchange.is_empty() {
            struct_ser.serialize_field("exchange", &self.exchange)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamIndexServiceLastMicroPrice {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "price",
            "last_trade_time",
            "lastTradeTime",
            "volume",
            "exchange",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Price,
            LastTradeTime,
            Volume,
            Exchange,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "price" => Ok(GeneratedField::Price),
                            "lastTradeTime" | "last_trade_time" => Ok(GeneratedField::LastTradeTime),
                            "volume" => Ok(GeneratedField::Volume),
                            "exchange" => Ok(GeneratedField::Exchange),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamIndexServiceLastMicroPrice;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamIndexServiceLastMicroPrice")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamIndexServiceLastMicroPrice, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut price__ = None;
                let mut last_trade_time__ = None;
                let mut volume__ = None;
                let mut exchange__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Price => {
                            if price__.is_some() {
                                return Err(serde::de::Error::duplicate_field("price"));
                            }
                            price__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::LastTradeTime => {
                            if last_trade_time__.is_some() {
                                return Err(serde::de::Error::duplicate_field("lastTradeTime"));
                            }
                            last_trade_time__ = map_.next_value()?;
                        }
                        GeneratedField::Volume => {
                            if volume__.is_some() {
                                return Err(serde::de::Error::duplicate_field("volume"));
                            }
                            volume__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Exchange => {
                            if exchange__.is_some() {
                                return Err(serde::de::Error::duplicate_field("exchange"));
                            }
                            exchange__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(StreamIndexServiceLastMicroPrice {
                    price: price__.unwrap_or_default(),
                    last_trade_time: last_trade_time__,
                    volume: volume__.unwrap_or_default(),
                    exchange: exchange__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamIndexServiceLastMicroPrice", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamIndexServiceQuarantine {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.cause != 0 {
            len += 1;
        }
        if self.since.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamIndexServiceQuarantine", len)?;
        if self.cause != 0 {
            let v = QuarantineCause::try_from(self.cause)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.cause)))?;
            struct_ser.serialize_field("cause", &v)?;
        }
        if let Some(v) = self.since.as_ref() {
            struct_ser.serialize_field("since", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamIndexServiceQuarantine {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "cause",
            "since",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Cause,
            Since,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "cause" => Ok(GeneratedField::Cause),
                            "since" => Ok(GeneratedField::Since),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamIndexServiceQuarantine;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamIndexServiceQuarantine")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamIndexServiceQuarantine, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut cause__ = None;
                let mut since__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Cause => {
                            if cause__.is_some() {
                                return Err(serde::de::Error::duplicate_field("cause"));
                            }
                            cause__ = Some(map_.next_value::<QuarantineCause>()? as i32);
                        }
                        GeneratedField::Since => {
                            if since__.is_some() {
                                return Err(serde::de::Error::duplicate_field("since"));
                            }
                            since__ = map_.next_value()?;
                        }
                    }
                }
                Ok(StreamIndexServiceQuarantine {
                    cause: cause__.unwrap_or_default(),
                    since: since__,
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamIndexServiceQuarantine", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamIndexServiceRequestV1 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.index_code.is_empty() {
            len += 1;
        }
        if !self.commodities.is_empty() {
            len += 1;
        }
        if self.interval.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamIndexServiceRequestV1", len)?;
        if !self.index_code.is_empty() {
            struct_ser.serialize_field("indexCode", &self.index_code)?;
        }
        if !self.commodities.is_empty() {
            let v = self.commodities.iter().cloned().map(|v| {
                StreamIndexCommodity::try_from(v)
                    .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", v)))
                }).collect::<std::result::Result<Vec<_>, _>>()?;
            struct_ser.serialize_field("commodities", &v)?;
        }
        if let Some(v) = self.interval.as_ref() {
            struct_ser.serialize_field("interval", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamIndexServiceRequestV1 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "index_code",
            "indexCode",
            "commodities",
            "interval",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            IndexCode,
            Commodities,
            Interval,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "indexCode" | "index_code" => Ok(GeneratedField::IndexCode),
                            "commodities" => Ok(GeneratedField::Commodities),
                            "interval" => Ok(GeneratedField::Interval),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamIndexServiceRequestV1;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamIndexServiceRequestV1")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamIndexServiceRequestV1, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut index_code__ = None;
                let mut commodities__ = None;
                let mut interval__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::IndexCode => {
                            if index_code__.is_some() {
                                return Err(serde::de::Error::duplicate_field("indexCode"));
                            }
                            index_code__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Commodities => {
                            if commodities__.is_some() {
                                return Err(serde::de::Error::duplicate_field("commodities"));
                            }
                            commodities__ = Some(map_.next_value::<Vec<StreamIndexCommodity>>()?.into_iter().map(|x| x as i32).collect());
                        }
                        GeneratedField::Interval => {
                            if interval__.is_some() {
                                return Err(serde::de::Error::duplicate_field("interval"));
                            }
                            interval__ = map_.next_value()?;
                        }
                    }
                }
                Ok(StreamIndexServiceRequestV1 {
                    index_code: index_code__.unwrap_or_default(),
                    commodities: commodities__.unwrap_or_default(),
                    interval: interval__,
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamIndexServiceRequestV1", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamIndexServiceResponseBaseAsset {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.asset.is_empty() {
            len += 1;
        }
        if self.weight != 0. {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamIndexServiceResponseBaseAsset", len)?;
        if !self.asset.is_empty() {
            struct_ser.serialize_field("asset", &self.asset)?;
        }
        if self.weight != 0. {
            struct_ser.serialize_field("weight", &self.weight)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamIndexServiceResponseBaseAsset {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "asset",
            "weight",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Asset,
            Weight,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "asset" => Ok(GeneratedField::Asset),
                            "weight" => Ok(GeneratedField::Weight),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamIndexServiceResponseBaseAsset;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamIndexServiceResponseBaseAsset")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamIndexServiceResponseBaseAsset, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut asset__ = None;
                let mut weight__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Asset => {
                            if asset__.is_some() {
                                return Err(serde::de::Error::duplicate_field("asset"));
                            }
                            asset__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Weight => {
                            if weight__.is_some() {
                                return Err(serde::de::Error::duplicate_field("weight"));
                            }
                            weight__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                    }
                }
                Ok(StreamIndexServiceResponseBaseAsset {
                    asset: asset__.unwrap_or_default(),
                    weight: weight__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamIndexServiceResponseBaseAsset", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamIndexServiceResponseInstruments {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.partition.is_empty() {
            len += 1;
        }
        if self.price != 0. {
            len += 1;
        }
        if self.volume != 0. {
            len += 1;
        }
        if self.count != 0 {
            len += 1;
        }
        if self.underlying_trade.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamIndexServiceResponseInstruments", len)?;
        if !self.partition.is_empty() {
            struct_ser.serialize_field("partition", &self.partition)?;
        }
        if self.price != 0. {
            struct_ser.serialize_field("price", &self.price)?;
        }
        if self.volume != 0. {
            struct_ser.serialize_field("volume", &self.volume)?;
        }
        if self.count != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("count", ToString::to_string(&self.count).as_str())?;
        }
        if let Some(v) = self.underlying_trade.as_ref() {
            struct_ser.serialize_field("underlyingTrade", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamIndexServiceResponseInstruments {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "partition",
            "price",
            "volume",
            "count",
            "underlying_trade",
            "underlyingTrade",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Partition,
            Price,
            Volume,
            Count,
            UnderlyingTrade,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "partition" => Ok(GeneratedField::Partition),
                            "price" => Ok(GeneratedField::Price),
                            "volume" => Ok(GeneratedField::Volume),
                            "count" => Ok(GeneratedField::Count),
                            "underlyingTrade" | "underlying_trade" => Ok(GeneratedField::UnderlyingTrade),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamIndexServiceResponseInstruments;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamIndexServiceResponseInstruments")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamIndexServiceResponseInstruments, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut partition__ = None;
                let mut price__ = None;
                let mut volume__ = None;
                let mut count__ = None;
                let mut underlying_trade__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Partition => {
                            if partition__.is_some() {
                                return Err(serde::de::Error::duplicate_field("partition"));
                            }
                            partition__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Price => {
                            if price__.is_some() {
                                return Err(serde::de::Error::duplicate_field("price"));
                            }
                            price__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Volume => {
                            if volume__.is_some() {
                                return Err(serde::de::Error::duplicate_field("volume"));
                            }
                            volume__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Count => {
                            if count__.is_some() {
                                return Err(serde::de::Error::duplicate_field("count"));
                            }
                            count__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::UnderlyingTrade => {
                            if underlying_trade__.is_some() {
                                return Err(serde::de::Error::duplicate_field("underlyingTrade"));
                            }
                            underlying_trade__ = map_.next_value()?;
                        }
                    }
                }
                Ok(StreamIndexServiceResponseInstruments {
                    partition: partition__.unwrap_or_default(),
                    price: price__.unwrap_or_default(),
                    volume: volume__.unwrap_or_default(),
                    count: count__.unwrap_or_default(),
                    underlying_trade: underlying_trade__,
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamIndexServiceResponseInstruments", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamIndexServiceResponsePairs {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.pair.is_empty() {
            len += 1;
        }
        if self.weight != 0. {
            len += 1;
        }
        if !self.instruments.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamIndexServiceResponsePairs", len)?;
        if !self.pair.is_empty() {
            struct_ser.serialize_field("pair", &self.pair)?;
        }
        if self.weight != 0. {
            struct_ser.serialize_field("weight", &self.weight)?;
        }
        if !self.instruments.is_empty() {
            struct_ser.serialize_field("instruments", &self.instruments)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamIndexServiceResponsePairs {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "pair",
            "weight",
            "instruments",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Pair,
            Weight,
            Instruments,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "pair" => Ok(GeneratedField::Pair),
                            "weight" => Ok(GeneratedField::Weight),
                            "instruments" => Ok(GeneratedField::Instruments),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamIndexServiceResponsePairs;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamIndexServiceResponsePairs")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamIndexServiceResponsePairs, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut pair__ = None;
                let mut weight__ = None;
                let mut instruments__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Pair => {
                            if pair__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pair"));
                            }
                            pair__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Weight => {
                            if weight__.is_some() {
                                return Err(serde::de::Error::duplicate_field("weight"));
                            }
                            weight__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Instruments => {
                            if instruments__.is_some() {
                                return Err(serde::de::Error::duplicate_field("instruments"));
                            }
                            instruments__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(StreamIndexServiceResponsePairs {
                    pair: pair__.unwrap_or_default(),
                    weight: weight__.unwrap_or_default(),
                    instruments: instruments__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamIndexServiceResponsePairs", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamIndexServiceResponsePercentage {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.percentage != 0. {
            len += 1;
        }
        if self.price != 0. {
            len += 1;
        }
        if !self.pairs.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamIndexServiceResponsePercentage", len)?;
        if self.percentage != 0. {
            struct_ser.serialize_field("percentage", &self.percentage)?;
        }
        if self.price != 0. {
            struct_ser.serialize_field("price", &self.price)?;
        }
        if !self.pairs.is_empty() {
            struct_ser.serialize_field("pairs", &self.pairs)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamIndexServiceResponsePercentage {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "percentage",
            "price",
            "pairs",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Percentage,
            Price,
            Pairs,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "percentage" => Ok(GeneratedField::Percentage),
                            "price" => Ok(GeneratedField::Price),
                            "pairs" => Ok(GeneratedField::Pairs),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamIndexServiceResponsePercentage;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamIndexServiceResponsePercentage")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamIndexServiceResponsePercentage, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut percentage__ = None;
                let mut price__ = None;
                let mut pairs__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Percentage => {
                            if percentage__.is_some() {
                                return Err(serde::de::Error::duplicate_field("percentage"));
                            }
                            percentage__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Price => {
                            if price__.is_some() {
                                return Err(serde::de::Error::duplicate_field("price"));
                            }
                            price__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Pairs => {
                            if pairs__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pairs"));
                            }
                            pairs__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(StreamIndexServiceResponsePercentage {
                    percentage: percentage__.unwrap_or_default(),
                    price: price__.unwrap_or_default(),
                    pairs: pairs__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamIndexServiceResponsePercentage", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamIndexServiceResponseV1 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.index_code.is_empty() {
            len += 1;
        }
        if self.commodity != 0 {
            len += 1;
        }
        if self.interval.is_some() {
            len += 1;
        }
        if !self.quote.is_empty() {
            len += 1;
        }
        if !self.bases.is_empty() {
            len += 1;
        }
        if !self.exchanges.is_empty() {
            len += 1;
        }
        if !self.percentages.is_empty() {
            len += 1;
        }
        if self.ts_event.is_some() {
            len += 1;
        }
        if !self.sequence_id.is_empty() {
            len += 1;
        }
        if self.last_ingest_time.is_some() {
            len += 1;
        }
        if self.last_anomaly_ingest_time.is_some() {
            len += 1;
        }
        if self.fallback_info.is_some() {
            len += 1;
        }
        if self.last_micro_price.is_some() {
            len += 1;
        }
        if self.restatement_status.is_some() {
            len += 1;
        }
        if self.correction_id.is_some() {
            len += 1;
        }
        if self.initial_publication_ts.is_some() {
            len += 1;
        }
        if self.incident_id.is_some() {
            len += 1;
        }
        if self.quarantine.is_some() {
            len += 1;
        }
        if self.kaiko_status != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamIndexServiceResponseV1", len)?;
        if !self.index_code.is_empty() {
            struct_ser.serialize_field("indexCode", &self.index_code)?;
        }
        if self.commodity != 0 {
            let v = StreamIndexCommodity::try_from(self.commodity)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.commodity)))?;
            struct_ser.serialize_field("commodity", &v)?;
        }
        if let Some(v) = self.interval.as_ref() {
            struct_ser.serialize_field("interval", v)?;
        }
        if !self.quote.is_empty() {
            struct_ser.serialize_field("quote", &self.quote)?;
        }
        if !self.bases.is_empty() {
            struct_ser.serialize_field("bases", &self.bases)?;
        }
        if !self.exchanges.is_empty() {
            struct_ser.serialize_field("exchanges", &self.exchanges)?;
        }
        if !self.percentages.is_empty() {
            struct_ser.serialize_field("percentages", &self.percentages)?;
        }
        if let Some(v) = self.ts_event.as_ref() {
            struct_ser.serialize_field("tsEvent", v)?;
        }
        if !self.sequence_id.is_empty() {
            struct_ser.serialize_field("sequenceId", &self.sequence_id)?;
        }
        if let Some(v) = self.last_ingest_time.as_ref() {
            struct_ser.serialize_field("lastIngestTime", v)?;
        }
        if let Some(v) = self.last_anomaly_ingest_time.as_ref() {
            struct_ser.serialize_field("lastAnomalyIngestTime", v)?;
        }
        if let Some(v) = self.fallback_info.as_ref() {
            struct_ser.serialize_field("fallbackInfo", v)?;
        }
        if let Some(v) = self.last_micro_price.as_ref() {
            struct_ser.serialize_field("lastMicroPrice", v)?;
        }
        if let Some(v) = self.restatement_status.as_ref() {
            struct_ser.serialize_field("restatementStatus", v)?;
        }
        if let Some(v) = self.correction_id.as_ref() {
            struct_ser.serialize_field("correctionId", v)?;
        }
        if let Some(v) = self.initial_publication_ts.as_ref() {
            struct_ser.serialize_field("initialPublicationTs", v)?;
        }
        if let Some(v) = self.incident_id.as_ref() {
            struct_ser.serialize_field("incidentId", v)?;
        }
        if let Some(v) = self.quarantine.as_ref() {
            struct_ser.serialize_field("quarantine", v)?;
        }
        if self.kaiko_status != 0 {
            let v = KaikoStatus::try_from(self.kaiko_status)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.kaiko_status)))?;
            struct_ser.serialize_field("kaikoStatus", &v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamIndexServiceResponseV1 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "index_code",
            "indexCode",
            "commodity",
            "interval",
            "quote",
            "bases",
            "exchanges",
            "percentages",
            "ts_event",
            "tsEvent",
            "sequence_id",
            "sequenceId",
            "last_ingest_time",
            "lastIngestTime",
            "last_anomaly_ingest_time",
            "lastAnomalyIngestTime",
            "fallback_info",
            "fallbackInfo",
            "last_micro_price",
            "lastMicroPrice",
            "restatement_status",
            "restatementStatus",
            "correction_id",
            "correctionId",
            "initial_publication_ts",
            "initialPublicationTs",
            "incident_id",
            "incidentId",
            "quarantine",
            "kaiko_status",
            "kaikoStatus",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            IndexCode,
            Commodity,
            Interval,
            Quote,
            Bases,
            Exchanges,
            Percentages,
            TsEvent,
            SequenceId,
            LastIngestTime,
            LastAnomalyIngestTime,
            FallbackInfo,
            LastMicroPrice,
            RestatementStatus,
            CorrectionId,
            InitialPublicationTs,
            IncidentId,
            Quarantine,
            KaikoStatus,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "indexCode" | "index_code" => Ok(GeneratedField::IndexCode),
                            "commodity" => Ok(GeneratedField::Commodity),
                            "interval" => Ok(GeneratedField::Interval),
                            "quote" => Ok(GeneratedField::Quote),
                            "bases" => Ok(GeneratedField::Bases),
                            "exchanges" => Ok(GeneratedField::Exchanges),
                            "percentages" => Ok(GeneratedField::Percentages),
                            "tsEvent" | "ts_event" => Ok(GeneratedField::TsEvent),
                            "sequenceId" | "sequence_id" => Ok(GeneratedField::SequenceId),
                            "lastIngestTime" | "last_ingest_time" => Ok(GeneratedField::LastIngestTime),
                            "lastAnomalyIngestTime" | "last_anomaly_ingest_time" => Ok(GeneratedField::LastAnomalyIngestTime),
                            "fallbackInfo" | "fallback_info" => Ok(GeneratedField::FallbackInfo),
                            "lastMicroPrice" | "last_micro_price" => Ok(GeneratedField::LastMicroPrice),
                            "restatementStatus" | "restatement_status" => Ok(GeneratedField::RestatementStatus),
                            "correctionId" | "correction_id" => Ok(GeneratedField::CorrectionId),
                            "initialPublicationTs" | "initial_publication_ts" => Ok(GeneratedField::InitialPublicationTs),
                            "incidentId" | "incident_id" => Ok(GeneratedField::IncidentId),
                            "quarantine" => Ok(GeneratedField::Quarantine),
                            "kaikoStatus" | "kaiko_status" => Ok(GeneratedField::KaikoStatus),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamIndexServiceResponseV1;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamIndexServiceResponseV1")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamIndexServiceResponseV1, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut index_code__ = None;
                let mut commodity__ = None;
                let mut interval__ = None;
                let mut quote__ = None;
                let mut bases__ = None;
                let mut exchanges__ = None;
                let mut percentages__ = None;
                let mut ts_event__ = None;
                let mut sequence_id__ = None;
                let mut last_ingest_time__ = None;
                let mut last_anomaly_ingest_time__ = None;
                let mut fallback_info__ = None;
                let mut last_micro_price__ = None;
                let mut restatement_status__ = None;
                let mut correction_id__ = None;
                let mut initial_publication_ts__ = None;
                let mut incident_id__ = None;
                let mut quarantine__ = None;
                let mut kaiko_status__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::IndexCode => {
                            if index_code__.is_some() {
                                return Err(serde::de::Error::duplicate_field("indexCode"));
                            }
                            index_code__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Commodity => {
                            if commodity__.is_some() {
                                return Err(serde::de::Error::duplicate_field("commodity"));
                            }
                            commodity__ = Some(map_.next_value::<StreamIndexCommodity>()? as i32);
                        }
                        GeneratedField::Interval => {
                            if interval__.is_some() {
                                return Err(serde::de::Error::duplicate_field("interval"));
                            }
                            interval__ = map_.next_value()?;
                        }
                        GeneratedField::Quote => {
                            if quote__.is_some() {
                                return Err(serde::de::Error::duplicate_field("quote"));
                            }
                            quote__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Bases => {
                            if bases__.is_some() {
                                return Err(serde::de::Error::duplicate_field("bases"));
                            }
                            bases__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Exchanges => {
                            if exchanges__.is_some() {
                                return Err(serde::de::Error::duplicate_field("exchanges"));
                            }
                            exchanges__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Percentages => {
                            if percentages__.is_some() {
                                return Err(serde::de::Error::duplicate_field("percentages"));
                            }
                            percentages__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TsEvent => {
                            if ts_event__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tsEvent"));
                            }
                            ts_event__ = map_.next_value()?;
                        }
                        GeneratedField::SequenceId => {
                            if sequence_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sequenceId"));
                            }
                            sequence_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::LastIngestTime => {
                            if last_ingest_time__.is_some() {
                                return Err(serde::de::Error::duplicate_field("lastIngestTime"));
                            }
                            last_ingest_time__ = map_.next_value()?;
                        }
                        GeneratedField::LastAnomalyIngestTime => {
                            if last_anomaly_ingest_time__.is_some() {
                                return Err(serde::de::Error::duplicate_field("lastAnomalyIngestTime"));
                            }
                            last_anomaly_ingest_time__ = map_.next_value()?;
                        }
                        GeneratedField::FallbackInfo => {
                            if fallback_info__.is_some() {
                                return Err(serde::de::Error::duplicate_field("fallbackInfo"));
                            }
                            fallback_info__ = map_.next_value()?;
                        }
                        GeneratedField::LastMicroPrice => {
                            if last_micro_price__.is_some() {
                                return Err(serde::de::Error::duplicate_field("lastMicroPrice"));
                            }
                            last_micro_price__ = map_.next_value()?;
                        }
                        GeneratedField::RestatementStatus => {
                            if restatement_status__.is_some() {
                                return Err(serde::de::Error::duplicate_field("restatementStatus"));
                            }
                            restatement_status__ = map_.next_value()?;
                        }
                        GeneratedField::CorrectionId => {
                            if correction_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("correctionId"));
                            }
                            correction_id__ = map_.next_value()?;
                        }
                        GeneratedField::InitialPublicationTs => {
                            if initial_publication_ts__.is_some() {
                                return Err(serde::de::Error::duplicate_field("initialPublicationTs"));
                            }
                            initial_publication_ts__ = map_.next_value()?;
                        }
                        GeneratedField::IncidentId => {
                            if incident_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("incidentId"));
                            }
                            incident_id__ = map_.next_value()?;
                        }
                        GeneratedField::Quarantine => {
                            if quarantine__.is_some() {
                                return Err(serde::de::Error::duplicate_field("quarantine"));
                            }
                            quarantine__ = map_.next_value()?;
                        }
                        GeneratedField::KaikoStatus => {
                            if kaiko_status__.is_some() {
                                return Err(serde::de::Error::duplicate_field("kaikoStatus"));
                            }
                            kaiko_status__ = Some(map_.next_value::<KaikoStatus>()? as i32);
                        }
                    }
                }
                Ok(StreamIndexServiceResponseV1 {
                    index_code: index_code__.unwrap_or_default(),
                    commodity: commodity__.unwrap_or_default(),
                    interval: interval__,
                    quote: quote__.unwrap_or_default(),
                    bases: bases__.unwrap_or_default(),
                    exchanges: exchanges__.unwrap_or_default(),
                    percentages: percentages__.unwrap_or_default(),
                    ts_event: ts_event__,
                    sequence_id: sequence_id__.unwrap_or_default(),
                    last_ingest_time: last_ingest_time__,
                    last_anomaly_ingest_time: last_anomaly_ingest_time__,
                    fallback_info: fallback_info__,
                    last_micro_price: last_micro_price__,
                    restatement_status: restatement_status__,
                    correction_id: correction_id__,
                    initial_publication_ts: initial_publication_ts__,
                    incident_id: incident_id__,
                    quarantine: quarantine__,
                    kaiko_status: kaiko_status__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamIndexServiceResponseV1", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamIndexServiceUnderlyingTrade {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.volume != 0. {
            len += 1;
        }
        if !self.exchange.is_empty() {
            len += 1;
        }
        if !self.id.is_empty() {
            len += 1;
        }
        if self.datetime.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamIndexServiceUnderlyingTrade", len)?;
        if self.volume != 0. {
            struct_ser.serialize_field("volume", &self.volume)?;
        }
        if !self.exchange.is_empty() {
            struct_ser.serialize_field("exchange", &self.exchange)?;
        }
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if let Some(v) = self.datetime.as_ref() {
            struct_ser.serialize_field("datetime", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamIndexServiceUnderlyingTrade {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "volume",
            "exchange",
            "id",
            "datetime",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Volume,
            Exchange,
            Id,
            Datetime,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "volume" => Ok(GeneratedField::Volume),
                            "exchange" => Ok(GeneratedField::Exchange),
                            "id" => Ok(GeneratedField::Id),
                            "datetime" => Ok(GeneratedField::Datetime),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamIndexServiceUnderlyingTrade;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamIndexServiceUnderlyingTrade")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamIndexServiceUnderlyingTrade, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut volume__ = None;
                let mut exchange__ = None;
                let mut id__ = None;
                let mut datetime__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Volume => {
                            if volume__.is_some() {
                                return Err(serde::de::Error::duplicate_field("volume"));
                            }
                            volume__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Exchange => {
                            if exchange__.is_some() {
                                return Err(serde::de::Error::duplicate_field("exchange"));
                            }
                            exchange__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Datetime => {
                            if datetime__.is_some() {
                                return Err(serde::de::Error::duplicate_field("datetime"));
                            }
                            datetime__ = map_.next_value()?;
                        }
                    }
                }
                Ok(StreamIndexServiceUnderlyingTrade {
                    volume: volume__.unwrap_or_default(),
                    exchange: exchange__.unwrap_or_default(),
                    id: id__.unwrap_or_default(),
                    datetime: datetime__,
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamIndexServiceUnderlyingTrade", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamIvSviParametersRequestV1 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.assets.is_some() {
            len += 1;
        }
        if !self.exchanges.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamIvSviParametersRequestV1", len)?;
        if let Some(v) = self.assets.as_ref() {
            struct_ser.serialize_field("assets", v)?;
        }
        if !self.exchanges.is_empty() {
            struct_ser.serialize_field("exchanges", &self.exchanges)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamIvSviParametersRequestV1 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "assets",
            "exchanges",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Assets,
            Exchanges,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "assets" => Ok(GeneratedField::Assets),
                            "exchanges" => Ok(GeneratedField::Exchanges),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamIvSviParametersRequestV1;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamIvSviParametersRequestV1")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamIvSviParametersRequestV1, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut assets__ = None;
                let mut exchanges__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Assets => {
                            if assets__.is_some() {
                                return Err(serde::de::Error::duplicate_field("assets"));
                            }
                            assets__ = map_.next_value()?;
                        }
                        GeneratedField::Exchanges => {
                            if exchanges__.is_some() {
                                return Err(serde::de::Error::duplicate_field("exchanges"));
                            }
                            exchanges__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(StreamIvSviParametersRequestV1 {
                    assets: assets__,
                    exchanges: exchanges__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamIvSviParametersRequestV1", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamIvSviParametersResponseV1 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.data_start_time.is_some() {
            len += 1;
        }
        if self.data_end_time.is_some() {
            len += 1;
        }
        if self.expiry.is_some() {
            len += 1;
        }
        if !self.exchanges.is_empty() {
            len += 1;
        }
        if !self.base.is_empty() {
            len += 1;
        }
        if !self.quote.is_empty() {
            len += 1;
        }
        if !self.time_to_expiry.is_empty() {
            len += 1;
        }
        if !self.atm_implied_variance.is_empty() {
            len += 1;
        }
        if !self.atm_skew.is_empty() {
            len += 1;
        }
        if !self.left_slope.is_empty() {
            len += 1;
        }
        if !self.right_slope.is_empty() {
            len += 1;
        }
        if !self.min_implied_variance.is_empty() {
            len += 1;
        }
        if !self.current_spot.is_empty() {
            len += 1;
        }
        if !self.interest_rate.is_empty() {
            len += 1;
        }
        if self.ts_event.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamIvSviParametersResponseV1", len)?;
        if let Some(v) = self.data_start_time.as_ref() {
            struct_ser.serialize_field("dataStartTime", v)?;
        }
        if let Some(v) = self.data_end_time.as_ref() {
            struct_ser.serialize_field("dataEndTime", v)?;
        }
        if let Some(v) = self.expiry.as_ref() {
            struct_ser.serialize_field("expiry", v)?;
        }
        if !self.exchanges.is_empty() {
            struct_ser.serialize_field("exchanges", &self.exchanges)?;
        }
        if !self.base.is_empty() {
            struct_ser.serialize_field("base", &self.base)?;
        }
        if !self.quote.is_empty() {
            struct_ser.serialize_field("quote", &self.quote)?;
        }
        if !self.time_to_expiry.is_empty() {
            struct_ser.serialize_field("timeToExpiry", &self.time_to_expiry)?;
        }
        if !self.atm_implied_variance.is_empty() {
            struct_ser.serialize_field("atmImpliedVariance", &self.atm_implied_variance)?;
        }
        if !self.atm_skew.is_empty() {
            struct_ser.serialize_field("atmSkew", &self.atm_skew)?;
        }
        if !self.left_slope.is_empty() {
            struct_ser.serialize_field("leftSlope", &self.left_slope)?;
        }
        if !self.right_slope.is_empty() {
            struct_ser.serialize_field("rightSlope", &self.right_slope)?;
        }
        if !self.min_implied_variance.is_empty() {
            struct_ser.serialize_field("minImpliedVariance", &self.min_implied_variance)?;
        }
        if !self.current_spot.is_empty() {
            struct_ser.serialize_field("currentSpot", &self.current_spot)?;
        }
        if !self.interest_rate.is_empty() {
            struct_ser.serialize_field("interestRate", &self.interest_rate)?;
        }
        if let Some(v) = self.ts_event.as_ref() {
            struct_ser.serialize_field("tsEvent", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamIvSviParametersResponseV1 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "data_start_time",
            "dataStartTime",
            "data_end_time",
            "dataEndTime",
            "expiry",
            "exchanges",
            "base",
            "quote",
            "time_to_expiry",
            "timeToExpiry",
            "atm_implied_variance",
            "atmImpliedVariance",
            "atm_skew",
            "atmSkew",
            "left_slope",
            "leftSlope",
            "right_slope",
            "rightSlope",
            "min_implied_variance",
            "minImpliedVariance",
            "current_spot",
            "currentSpot",
            "interest_rate",
            "interestRate",
            "ts_event",
            "tsEvent",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            DataStartTime,
            DataEndTime,
            Expiry,
            Exchanges,
            Base,
            Quote,
            TimeToExpiry,
            AtmImpliedVariance,
            AtmSkew,
            LeftSlope,
            RightSlope,
            MinImpliedVariance,
            CurrentSpot,
            InterestRate,
            TsEvent,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "dataStartTime" | "data_start_time" => Ok(GeneratedField::DataStartTime),
                            "dataEndTime" | "data_end_time" => Ok(GeneratedField::DataEndTime),
                            "expiry" => Ok(GeneratedField::Expiry),
                            "exchanges" => Ok(GeneratedField::Exchanges),
                            "base" => Ok(GeneratedField::Base),
                            "quote" => Ok(GeneratedField::Quote),
                            "timeToExpiry" | "time_to_expiry" => Ok(GeneratedField::TimeToExpiry),
                            "atmImpliedVariance" | "atm_implied_variance" => Ok(GeneratedField::AtmImpliedVariance),
                            "atmSkew" | "atm_skew" => Ok(GeneratedField::AtmSkew),
                            "leftSlope" | "left_slope" => Ok(GeneratedField::LeftSlope),
                            "rightSlope" | "right_slope" => Ok(GeneratedField::RightSlope),
                            "minImpliedVariance" | "min_implied_variance" => Ok(GeneratedField::MinImpliedVariance),
                            "currentSpot" | "current_spot" => Ok(GeneratedField::CurrentSpot),
                            "interestRate" | "interest_rate" => Ok(GeneratedField::InterestRate),
                            "tsEvent" | "ts_event" => Ok(GeneratedField::TsEvent),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamIvSviParametersResponseV1;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamIvSviParametersResponseV1")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamIvSviParametersResponseV1, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut data_start_time__ = None;
                let mut data_end_time__ = None;
                let mut expiry__ = None;
                let mut exchanges__ = None;
                let mut base__ = None;
                let mut quote__ = None;
                let mut time_to_expiry__ = None;
                let mut atm_implied_variance__ = None;
                let mut atm_skew__ = None;
                let mut left_slope__ = None;
                let mut right_slope__ = None;
                let mut min_implied_variance__ = None;
                let mut current_spot__ = None;
                let mut interest_rate__ = None;
                let mut ts_event__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::DataStartTime => {
                            if data_start_time__.is_some() {
                                return Err(serde::de::Error::duplicate_field("dataStartTime"));
                            }
                            data_start_time__ = map_.next_value()?;
                        }
                        GeneratedField::DataEndTime => {
                            if data_end_time__.is_some() {
                                return Err(serde::de::Error::duplicate_field("dataEndTime"));
                            }
                            data_end_time__ = map_.next_value()?;
                        }
                        GeneratedField::Expiry => {
                            if expiry__.is_some() {
                                return Err(serde::de::Error::duplicate_field("expiry"));
                            }
                            expiry__ = map_.next_value()?;
                        }
                        GeneratedField::Exchanges => {
                            if exchanges__.is_some() {
                                return Err(serde::de::Error::duplicate_field("exchanges"));
                            }
                            exchanges__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Base => {
                            if base__.is_some() {
                                return Err(serde::de::Error::duplicate_field("base"));
                            }
                            base__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Quote => {
                            if quote__.is_some() {
                                return Err(serde::de::Error::duplicate_field("quote"));
                            }
                            quote__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TimeToExpiry => {
                            if time_to_expiry__.is_some() {
                                return Err(serde::de::Error::duplicate_field("timeToExpiry"));
                            }
                            time_to_expiry__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AtmImpliedVariance => {
                            if atm_implied_variance__.is_some() {
                                return Err(serde::de::Error::duplicate_field("atmImpliedVariance"));
                            }
                            atm_implied_variance__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AtmSkew => {
                            if atm_skew__.is_some() {
                                return Err(serde::de::Error::duplicate_field("atmSkew"));
                            }
                            atm_skew__ = Some(map_.next_value()?);
                        }
                        GeneratedField::LeftSlope => {
                            if left_slope__.is_some() {
                                return Err(serde::de::Error::duplicate_field("leftSlope"));
                            }
                            left_slope__ = Some(map_.next_value()?);
                        }
                        GeneratedField::RightSlope => {
                            if right_slope__.is_some() {
                                return Err(serde::de::Error::duplicate_field("rightSlope"));
                            }
                            right_slope__ = Some(map_.next_value()?);
                        }
                        GeneratedField::MinImpliedVariance => {
                            if min_implied_variance__.is_some() {
                                return Err(serde::de::Error::duplicate_field("minImpliedVariance"));
                            }
                            min_implied_variance__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CurrentSpot => {
                            if current_spot__.is_some() {
                                return Err(serde::de::Error::duplicate_field("currentSpot"));
                            }
                            current_spot__ = Some(map_.next_value()?);
                        }
                        GeneratedField::InterestRate => {
                            if interest_rate__.is_some() {
                                return Err(serde::de::Error::duplicate_field("interestRate"));
                            }
                            interest_rate__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TsEvent => {
                            if ts_event__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tsEvent"));
                            }
                            ts_event__ = map_.next_value()?;
                        }
                    }
                }
                Ok(StreamIvSviParametersResponseV1 {
                    data_start_time: data_start_time__,
                    data_end_time: data_end_time__,
                    expiry: expiry__,
                    exchanges: exchanges__.unwrap_or_default(),
                    base: base__.unwrap_or_default(),
                    quote: quote__.unwrap_or_default(),
                    time_to_expiry: time_to_expiry__.unwrap_or_default(),
                    atm_implied_variance: atm_implied_variance__.unwrap_or_default(),
                    atm_skew: atm_skew__.unwrap_or_default(),
                    left_slope: left_slope__.unwrap_or_default(),
                    right_slope: right_slope__.unwrap_or_default(),
                    min_implied_variance: min_implied_variance__.unwrap_or_default(),
                    current_spot: current_spot__.unwrap_or_default(),
                    interest_rate: interest_rate__.unwrap_or_default(),
                    ts_event: ts_event__,
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamIvSviParametersResponseV1", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamLiquidationEventsRequestV1 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.instrument_criteria.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamLiquidationEventsRequestV1", len)?;
        if let Some(v) = self.instrument_criteria.as_ref() {
            struct_ser.serialize_field("instrumentCriteria", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamLiquidationEventsRequestV1 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "instrument_criteria",
            "instrumentCriteria",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            InstrumentCriteria,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "instrumentCriteria" | "instrument_criteria" => Ok(GeneratedField::InstrumentCriteria),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamLiquidationEventsRequestV1;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamLiquidationEventsRequestV1")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamLiquidationEventsRequestV1, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut instrument_criteria__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::InstrumentCriteria => {
                            if instrument_criteria__.is_some() {
                                return Err(serde::de::Error::duplicate_field("instrumentCriteria"));
                            }
                            instrument_criteria__ = map_.next_value()?;
                        }
                    }
                }
                Ok(StreamLiquidationEventsRequestV1 {
                    instrument_criteria: instrument_criteria__,
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamLiquidationEventsRequestV1", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamLiquidationEventsResponseV1 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.exchange.is_empty() {
            len += 1;
        }
        if !self.class.is_empty() {
            len += 1;
        }
        if !self.code.is_empty() {
            len += 1;
        }
        if !self.exchange_pair_code.is_empty() {
            len += 1;
        }
        if !self.base_asset.is_empty() {
            len += 1;
        }
        if !self.quote_asset.is_empty() {
            len += 1;
        }
        if !self.id.is_empty() {
            len += 1;
        }
        if self.side != 0 {
            len += 1;
        }
        if self.position_side != 0 {
            len += 1;
        }
        if self.price != 0. {
            len += 1;
        }
        if self.bankruptcy_price != 0. {
            len += 1;
        }
        if self.quantity != 0. {
            len += 1;
        }
        if self.quote_quantity != 0. {
            len += 1;
        }
        if self.usd_quantity != 0. {
            len += 1;
        }
        if self.rate != 0. {
            len += 1;
        }
        if !self.sequence_id.is_empty() {
            len += 1;
        }
        if self.ts_exchange.is_some() {
            len += 1;
        }
        if self.ts_collection.is_some() {
            len += 1;
        }
        if self.ts_event.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamLiquidationEventsResponseV1", len)?;
        if !self.exchange.is_empty() {
            struct_ser.serialize_field("exchange", &self.exchange)?;
        }
        if !self.class.is_empty() {
            struct_ser.serialize_field("class", &self.class)?;
        }
        if !self.code.is_empty() {
            struct_ser.serialize_field("code", &self.code)?;
        }
        if !self.exchange_pair_code.is_empty() {
            struct_ser.serialize_field("exchangePairCode", &self.exchange_pair_code)?;
        }
        if !self.base_asset.is_empty() {
            struct_ser.serialize_field("baseAsset", &self.base_asset)?;
        }
        if !self.quote_asset.is_empty() {
            struct_ser.serialize_field("quoteAsset", &self.quote_asset)?;
        }
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if self.side != 0 {
            let v = stream_liquidation_events_response_v1::LiquidationSide::try_from(self.side)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.side)))?;
            struct_ser.serialize_field("side", &v)?;
        }
        if self.position_side != 0 {
            let v = stream_liquidation_events_response_v1::PositionSide::try_from(self.position_side)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.position_side)))?;
            struct_ser.serialize_field("positionSide", &v)?;
        }
        if self.price != 0. {
            struct_ser.serialize_field("price", &self.price)?;
        }
        if self.bankruptcy_price != 0. {
            struct_ser.serialize_field("bankruptcyPrice", &self.bankruptcy_price)?;
        }
        if self.quantity != 0. {
            struct_ser.serialize_field("quantity", &self.quantity)?;
        }
        if self.quote_quantity != 0. {
            struct_ser.serialize_field("quoteQuantity", &self.quote_quantity)?;
        }
        if self.usd_quantity != 0. {
            struct_ser.serialize_field("usdQuantity", &self.usd_quantity)?;
        }
        if self.rate != 0. {
            struct_ser.serialize_field("rate", &self.rate)?;
        }
        if !self.sequence_id.is_empty() {
            struct_ser.serialize_field("sequenceId", &self.sequence_id)?;
        }
        if let Some(v) = self.ts_exchange.as_ref() {
            struct_ser.serialize_field("tsExchange", v)?;
        }
        if let Some(v) = self.ts_collection.as_ref() {
            struct_ser.serialize_field("tsCollection", v)?;
        }
        if let Some(v) = self.ts_event.as_ref() {
            struct_ser.serialize_field("tsEvent", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamLiquidationEventsResponseV1 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "exchange",
            "class",
            "code",
            "exchange_pair_code",
            "exchangePairCode",
            "base_asset",
            "baseAsset",
            "quote_asset",
            "quoteAsset",
            "id",
            "side",
            "position_side",
            "positionSide",
            "price",
            "bankruptcy_price",
            "bankruptcyPrice",
            "quantity",
            "quote_quantity",
            "quoteQuantity",
            "usd_quantity",
            "usdQuantity",
            "rate",
            "sequence_id",
            "sequenceId",
            "ts_exchange",
            "tsExchange",
            "ts_collection",
            "tsCollection",
            "ts_event",
            "tsEvent",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Exchange,
            Class,
            Code,
            ExchangePairCode,
            BaseAsset,
            QuoteAsset,
            Id,
            Side,
            PositionSide,
            Price,
            BankruptcyPrice,
            Quantity,
            QuoteQuantity,
            UsdQuantity,
            Rate,
            SequenceId,
            TsExchange,
            TsCollection,
            TsEvent,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "exchange" => Ok(GeneratedField::Exchange),
                            "class" => Ok(GeneratedField::Class),
                            "code" => Ok(GeneratedField::Code),
                            "exchangePairCode" | "exchange_pair_code" => Ok(GeneratedField::ExchangePairCode),
                            "baseAsset" | "base_asset" => Ok(GeneratedField::BaseAsset),
                            "quoteAsset" | "quote_asset" => Ok(GeneratedField::QuoteAsset),
                            "id" => Ok(GeneratedField::Id),
                            "side" => Ok(GeneratedField::Side),
                            "positionSide" | "position_side" => Ok(GeneratedField::PositionSide),
                            "price" => Ok(GeneratedField::Price),
                            "bankruptcyPrice" | "bankruptcy_price" => Ok(GeneratedField::BankruptcyPrice),
                            "quantity" => Ok(GeneratedField::Quantity),
                            "quoteQuantity" | "quote_quantity" => Ok(GeneratedField::QuoteQuantity),
                            "usdQuantity" | "usd_quantity" => Ok(GeneratedField::UsdQuantity),
                            "rate" => Ok(GeneratedField::Rate),
                            "sequenceId" | "sequence_id" => Ok(GeneratedField::SequenceId),
                            "tsExchange" | "ts_exchange" => Ok(GeneratedField::TsExchange),
                            "tsCollection" | "ts_collection" => Ok(GeneratedField::TsCollection),
                            "tsEvent" | "ts_event" => Ok(GeneratedField::TsEvent),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamLiquidationEventsResponseV1;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamLiquidationEventsResponseV1")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamLiquidationEventsResponseV1, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut exchange__ = None;
                let mut class__ = None;
                let mut code__ = None;
                let mut exchange_pair_code__ = None;
                let mut base_asset__ = None;
                let mut quote_asset__ = None;
                let mut id__ = None;
                let mut side__ = None;
                let mut position_side__ = None;
                let mut price__ = None;
                let mut bankruptcy_price__ = None;
                let mut quantity__ = None;
                let mut quote_quantity__ = None;
                let mut usd_quantity__ = None;
                let mut rate__ = None;
                let mut sequence_id__ = None;
                let mut ts_exchange__ = None;
                let mut ts_collection__ = None;
                let mut ts_event__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Exchange => {
                            if exchange__.is_some() {
                                return Err(serde::de::Error::duplicate_field("exchange"));
                            }
                            exchange__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Class => {
                            if class__.is_some() {
                                return Err(serde::de::Error::duplicate_field("class"));
                            }
                            class__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Code => {
                            if code__.is_some() {
                                return Err(serde::de::Error::duplicate_field("code"));
                            }
                            code__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ExchangePairCode => {
                            if exchange_pair_code__.is_some() {
                                return Err(serde::de::Error::duplicate_field("exchangePairCode"));
                            }
                            exchange_pair_code__ = Some(map_.next_value()?);
                        }
                        GeneratedField::BaseAsset => {
                            if base_asset__.is_some() {
                                return Err(serde::de::Error::duplicate_field("baseAsset"));
                            }
                            base_asset__ = Some(map_.next_value()?);
                        }
                        GeneratedField::QuoteAsset => {
                            if quote_asset__.is_some() {
                                return Err(serde::de::Error::duplicate_field("quoteAsset"));
                            }
                            quote_asset__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Side => {
                            if side__.is_some() {
                                return Err(serde::de::Error::duplicate_field("side"));
                            }
                            side__ = Some(map_.next_value::<stream_liquidation_events_response_v1::LiquidationSide>()? as i32);
                        }
                        GeneratedField::PositionSide => {
                            if position_side__.is_some() {
                                return Err(serde::de::Error::duplicate_field("positionSide"));
                            }
                            position_side__ = Some(map_.next_value::<stream_liquidation_events_response_v1::PositionSide>()? as i32);
                        }
                        GeneratedField::Price => {
                            if price__.is_some() {
                                return Err(serde::de::Error::duplicate_field("price"));
                            }
                            price__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::BankruptcyPrice => {
                            if bankruptcy_price__.is_some() {
                                return Err(serde::de::Error::duplicate_field("bankruptcyPrice"));
                            }
                            bankruptcy_price__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Quantity => {
                            if quantity__.is_some() {
                                return Err(serde::de::Error::duplicate_field("quantity"));
                            }
                            quantity__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::QuoteQuantity => {
                            if quote_quantity__.is_some() {
                                return Err(serde::de::Error::duplicate_field("quoteQuantity"));
                            }
                            quote_quantity__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::UsdQuantity => {
                            if usd_quantity__.is_some() {
                                return Err(serde::de::Error::duplicate_field("usdQuantity"));
                            }
                            usd_quantity__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Rate => {
                            if rate__.is_some() {
                                return Err(serde::de::Error::duplicate_field("rate"));
                            }
                            rate__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::SequenceId => {
                            if sequence_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sequenceId"));
                            }
                            sequence_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TsExchange => {
                            if ts_exchange__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tsExchange"));
                            }
                            ts_exchange__ = map_.next_value()?;
                        }
                        GeneratedField::TsCollection => {
                            if ts_collection__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tsCollection"));
                            }
                            ts_collection__ = map_.next_value()?;
                        }
                        GeneratedField::TsEvent => {
                            if ts_event__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tsEvent"));
                            }
                            ts_event__ = map_.next_value()?;
                        }
                    }
                }
                Ok(StreamLiquidationEventsResponseV1 {
                    exchange: exchange__.unwrap_or_default(),
                    class: class__.unwrap_or_default(),
                    code: code__.unwrap_or_default(),
                    exchange_pair_code: exchange_pair_code__.unwrap_or_default(),
                    base_asset: base_asset__.unwrap_or_default(),
                    quote_asset: quote_asset__.unwrap_or_default(),
                    id: id__.unwrap_or_default(),
                    side: side__.unwrap_or_default(),
                    position_side: position_side__.unwrap_or_default(),
                    price: price__.unwrap_or_default(),
                    bankruptcy_price: bankruptcy_price__.unwrap_or_default(),
                    quantity: quantity__.unwrap_or_default(),
                    quote_quantity: quote_quantity__.unwrap_or_default(),
                    usd_quantity: usd_quantity__.unwrap_or_default(),
                    rate: rate__.unwrap_or_default(),
                    sequence_id: sequence_id__.unwrap_or_default(),
                    ts_exchange: ts_exchange__,
                    ts_collection: ts_collection__,
                    ts_event: ts_event__,
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamLiquidationEventsResponseV1", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for stream_liquidation_events_response_v1::LiquidationSide {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::SideUnknown => "SIDE_UNKNOWN",
            Self::Buy => "BUY",
            Self::Sell => "SELL",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for stream_liquidation_events_response_v1::LiquidationSide {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "SIDE_UNKNOWN",
            "BUY",
            "SELL",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = stream_liquidation_events_response_v1::LiquidationSide;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(formatter, "expected one of: {:?}", &FIELDS)
            }

            fn visit_i64<E>(self, v: i64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Signed(v), &self)
                    })
            }

            fn visit_u64<E>(self, v: u64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Unsigned(v), &self)
                    })
            }

            fn visit_str<E>(self, value: &str) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                match value {
                    "SIDE_UNKNOWN" => Ok(stream_liquidation_events_response_v1::LiquidationSide::SideUnknown),
                    "BUY" => Ok(stream_liquidation_events_response_v1::LiquidationSide::Buy),
                    "SELL" => Ok(stream_liquidation_events_response_v1::LiquidationSide::Sell),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for stream_liquidation_events_response_v1::PositionSide {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unknown => "POSITION_SIDE_UNKNOWN",
            Self::Long => "LONG",
            Self::Short => "SHORT",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for stream_liquidation_events_response_v1::PositionSide {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "POSITION_SIDE_UNKNOWN",
            "LONG",
            "SHORT",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = stream_liquidation_events_response_v1::PositionSide;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(formatter, "expected one of: {:?}", &FIELDS)
            }

            fn visit_i64<E>(self, v: i64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Signed(v), &self)
                    })
            }

            fn visit_u64<E>(self, v: u64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Unsigned(v), &self)
                    })
            }

            fn visit_str<E>(self, value: &str) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                match value {
                    "POSITION_SIDE_UNKNOWN" => Ok(stream_liquidation_events_response_v1::PositionSide::Unknown),
                    "LONG" => Ok(stream_liquidation_events_response_v1::PositionSide::Long),
                    "SHORT" => Ok(stream_liquidation_events_response_v1::PositionSide::Short),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for StreamMarketUpdateCommodity {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::SmucUnknown => "SMUC_UNKNOWN",
            Self::SmucTrade => "SMUC_TRADE",
            Self::SmucTopOfBook => "SMUC_TOP_OF_BOOK",
            Self::SmucFullOrderBook => "SMUC_FULL_ORDER_BOOK",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for StreamMarketUpdateCommodity {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "SMUC_UNKNOWN",
            "SMUC_TRADE",
            "SMUC_TOP_OF_BOOK",
            "SMUC_FULL_ORDER_BOOK",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamMarketUpdateCommodity;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(formatter, "expected one of: {:?}", &FIELDS)
            }

            fn visit_i64<E>(self, v: i64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Signed(v), &self)
                    })
            }

            fn visit_u64<E>(self, v: u64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Unsigned(v), &self)
                    })
            }

            fn visit_str<E>(self, value: &str) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                match value {
                    "SMUC_UNKNOWN" => Ok(StreamMarketUpdateCommodity::SmucUnknown),
                    "SMUC_TRADE" => Ok(StreamMarketUpdateCommodity::SmucTrade),
                    "SMUC_TOP_OF_BOOK" => Ok(StreamMarketUpdateCommodity::SmucTopOfBook),
                    "SMUC_FULL_ORDER_BOOK" => Ok(StreamMarketUpdateCommodity::SmucFullOrderBook),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for StreamMarketUpdateRequestV1 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.instrument_criteria.is_some() {
            len += 1;
        }
        if !self.commodities.is_empty() {
            len += 1;
        }
        if self.interval.is_some() {
            len += 1;
        }
        if self.snapshot_type != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamMarketUpdateRequestV1", len)?;
        if let Some(v) = self.instrument_criteria.as_ref() {
            struct_ser.serialize_field("instrumentCriteria", v)?;
        }
        if !self.commodities.is_empty() {
            let v = self.commodities.iter().cloned().map(|v| {
                StreamMarketUpdateCommodity::try_from(v)
                    .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", v)))
                }).collect::<std::result::Result<Vec<_>, _>>()?;
            struct_ser.serialize_field("commodities", &v)?;
        }
        if let Some(v) = self.interval.as_ref() {
            struct_ser.serialize_field("interval", v)?;
        }
        if self.snapshot_type != 0 {
            let v = stream_market_update_request_v1::OrderbookSnapshotType::try_from(self.snapshot_type)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.snapshot_type)))?;
            struct_ser.serialize_field("snapshotType", &v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamMarketUpdateRequestV1 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "instrument_criteria",
            "instrumentCriteria",
            "commodities",
            "interval",
            "snapshot_type",
            "snapshotType",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            InstrumentCriteria,
            Commodities,
            Interval,
            SnapshotType,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "instrumentCriteria" | "instrument_criteria" => Ok(GeneratedField::InstrumentCriteria),
                            "commodities" => Ok(GeneratedField::Commodities),
                            "interval" => Ok(GeneratedField::Interval),
                            "snapshotType" | "snapshot_type" => Ok(GeneratedField::SnapshotType),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamMarketUpdateRequestV1;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamMarketUpdateRequestV1")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamMarketUpdateRequestV1, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut instrument_criteria__ = None;
                let mut commodities__ = None;
                let mut interval__ = None;
                let mut snapshot_type__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::InstrumentCriteria => {
                            if instrument_criteria__.is_some() {
                                return Err(serde::de::Error::duplicate_field("instrumentCriteria"));
                            }
                            instrument_criteria__ = map_.next_value()?;
                        }
                        GeneratedField::Commodities => {
                            if commodities__.is_some() {
                                return Err(serde::de::Error::duplicate_field("commodities"));
                            }
                            commodities__ = Some(map_.next_value::<Vec<StreamMarketUpdateCommodity>>()?.into_iter().map(|x| x as i32).collect());
                        }
                        GeneratedField::Interval => {
                            if interval__.is_some() {
                                return Err(serde::de::Error::duplicate_field("interval"));
                            }
                            interval__ = map_.next_value()?;
                        }
                        GeneratedField::SnapshotType => {
                            if snapshot_type__.is_some() {
                                return Err(serde::de::Error::duplicate_field("snapshotType"));
                            }
                            snapshot_type__ = Some(map_.next_value::<stream_market_update_request_v1::OrderbookSnapshotType>()? as i32);
                        }
                    }
                }
                Ok(StreamMarketUpdateRequestV1 {
                    instrument_criteria: instrument_criteria__,
                    commodities: commodities__.unwrap_or_default(),
                    interval: interval__,
                    snapshot_type: snapshot_type__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamMarketUpdateRequestV1", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for stream_market_update_request_v1::OrderbookSnapshotType {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unknown => "UNKNOWN",
            Self::TenPercent => "TEN_PERCENT",
            Self::Full => "FULL",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for stream_market_update_request_v1::OrderbookSnapshotType {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "UNKNOWN",
            "TEN_PERCENT",
            "FULL",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = stream_market_update_request_v1::OrderbookSnapshotType;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(formatter, "expected one of: {:?}", &FIELDS)
            }

            fn visit_i64<E>(self, v: i64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Signed(v), &self)
                    })
            }

            fn visit_u64<E>(self, v: u64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Unsigned(v), &self)
                    })
            }

            fn visit_str<E>(self, value: &str) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                match value {
                    "UNKNOWN" => Ok(stream_market_update_request_v1::OrderbookSnapshotType::Unknown),
                    "TEN_PERCENT" => Ok(stream_market_update_request_v1::OrderbookSnapshotType::TenPercent),
                    "FULL" => Ok(stream_market_update_request_v1::OrderbookSnapshotType::Full),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for StreamMarketUpdateResponseV1 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.commodity != 0 {
            len += 1;
        }
        if self.amount != 0. {
            len += 1;
        }
        if !self.class.is_empty() {
            len += 1;
        }
        if !self.code.is_empty() {
            len += 1;
        }
        if !self.exchange.is_empty() {
            len += 1;
        }
        if !self.sequence_id.is_empty() {
            len += 1;
        }
        if !self.id.is_empty() {
            len += 1;
        }
        if self.price != 0. {
            len += 1;
        }
        if self.ts_exchange.is_some() {
            len += 1;
        }
        if self.ts_collection.is_some() {
            len += 1;
        }
        if self.ts_event.is_some() {
            len += 1;
        }
        if self.update_type != 0 {
            len += 1;
        }
        if self.snapshot.is_some() {
            len += 1;
        }
        if !self.additional_properties.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamMarketUpdateResponseV1", len)?;
        if self.commodity != 0 {
            let v = StreamMarketUpdateCommodity::try_from(self.commodity)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.commodity)))?;
            struct_ser.serialize_field("commodity", &v)?;
        }
        if self.amount != 0. {
            struct_ser.serialize_field("amount", &self.amount)?;
        }
        if !self.class.is_empty() {
            struct_ser.serialize_field("class", &self.class)?;
        }
        if !self.code.is_empty() {
            struct_ser.serialize_field("code", &self.code)?;
        }
        if !self.exchange.is_empty() {
            struct_ser.serialize_field("exchange", &self.exchange)?;
        }
        if !self.sequence_id.is_empty() {
            struct_ser.serialize_field("sequenceId", &self.sequence_id)?;
        }
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if self.price != 0. {
            struct_ser.serialize_field("price", &self.price)?;
        }
        if let Some(v) = self.ts_exchange.as_ref() {
            struct_ser.serialize_field("tsExchange", v)?;
        }
        if let Some(v) = self.ts_collection.as_ref() {
            struct_ser.serialize_field("tsCollection", v)?;
        }
        if let Some(v) = self.ts_event.as_ref() {
            struct_ser.serialize_field("tsEvent", v)?;
        }
        if self.update_type != 0 {
            let v = stream_market_update_response_v1::StreamMarketUpdateType::try_from(self.update_type)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.update_type)))?;
            struct_ser.serialize_field("updateType", &v)?;
        }
        if let Some(v) = self.snapshot.as_ref() {
            struct_ser.serialize_field("snapshot", v)?;
        }
        if !self.additional_properties.is_empty() {
            struct_ser.serialize_field("additionalProperties", &self.additional_properties)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamMarketUpdateResponseV1 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "commodity",
            "amount",
            "class",
            "code",
            "exchange",
            "sequence_id",
            "sequenceId",
            "id",
            "price",
            "ts_exchange",
            "tsExchange",
            "ts_collection",
            "tsCollection",
            "ts_event",
            "tsEvent",
            "update_type",
            "updateType",
            "snapshot",
            "additional_properties",
            "additionalProperties",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Commodity,
            Amount,
            Class,
            Code,
            Exchange,
            SequenceId,
            Id,
            Price,
            TsExchange,
            TsCollection,
            TsEvent,
            UpdateType,
            Snapshot,
            AdditionalProperties,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "commodity" => Ok(GeneratedField::Commodity),
                            "amount" => Ok(GeneratedField::Amount),
                            "class" => Ok(GeneratedField::Class),
                            "code" => Ok(GeneratedField::Code),
                            "exchange" => Ok(GeneratedField::Exchange),
                            "sequenceId" | "sequence_id" => Ok(GeneratedField::SequenceId),
                            "id" => Ok(GeneratedField::Id),
                            "price" => Ok(GeneratedField::Price),
                            "tsExchange" | "ts_exchange" => Ok(GeneratedField::TsExchange),
                            "tsCollection" | "ts_collection" => Ok(GeneratedField::TsCollection),
                            "tsEvent" | "ts_event" => Ok(GeneratedField::TsEvent),
                            "updateType" | "update_type" => Ok(GeneratedField::UpdateType),
                            "snapshot" => Ok(GeneratedField::Snapshot),
                            "additionalProperties" | "additional_properties" => Ok(GeneratedField::AdditionalProperties),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamMarketUpdateResponseV1;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamMarketUpdateResponseV1")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamMarketUpdateResponseV1, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut commodity__ = None;
                let mut amount__ = None;
                let mut class__ = None;
                let mut code__ = None;
                let mut exchange__ = None;
                let mut sequence_id__ = None;
                let mut id__ = None;
                let mut price__ = None;
                let mut ts_exchange__ = None;
                let mut ts_collection__ = None;
                let mut ts_event__ = None;
                let mut update_type__ = None;
                let mut snapshot__ = None;
                let mut additional_properties__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Commodity => {
                            if commodity__.is_some() {
                                return Err(serde::de::Error::duplicate_field("commodity"));
                            }
                            commodity__ = Some(map_.next_value::<StreamMarketUpdateCommodity>()? as i32);
                        }
                        GeneratedField::Amount => {
                            if amount__.is_some() {
                                return Err(serde::de::Error::duplicate_field("amount"));
                            }
                            amount__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Class => {
                            if class__.is_some() {
                                return Err(serde::de::Error::duplicate_field("class"));
                            }
                            class__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Code => {
                            if code__.is_some() {
                                return Err(serde::de::Error::duplicate_field("code"));
                            }
                            code__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Exchange => {
                            if exchange__.is_some() {
                                return Err(serde::de::Error::duplicate_field("exchange"));
                            }
                            exchange__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SequenceId => {
                            if sequence_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sequenceId"));
                            }
                            sequence_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Price => {
                            if price__.is_some() {
                                return Err(serde::de::Error::duplicate_field("price"));
                            }
                            price__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::TsExchange => {
                            if ts_exchange__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tsExchange"));
                            }
                            ts_exchange__ = map_.next_value()?;
                        }
                        GeneratedField::TsCollection => {
                            if ts_collection__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tsCollection"));
                            }
                            ts_collection__ = map_.next_value()?;
                        }
                        GeneratedField::TsEvent => {
                            if ts_event__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tsEvent"));
                            }
                            ts_event__ = map_.next_value()?;
                        }
                        GeneratedField::UpdateType => {
                            if update_type__.is_some() {
                                return Err(serde::de::Error::duplicate_field("updateType"));
                            }
                            update_type__ = Some(map_.next_value::<stream_market_update_response_v1::StreamMarketUpdateType>()? as i32);
                        }
                        GeneratedField::Snapshot => {
                            if snapshot__.is_some() {
                                return Err(serde::de::Error::duplicate_field("snapshot"));
                            }
                            snapshot__ = map_.next_value()?;
                        }
                        GeneratedField::AdditionalProperties => {
                            if additional_properties__.is_some() {
                                return Err(serde::de::Error::duplicate_field("additionalProperties"));
                            }
                            additional_properties__ = Some(
                                map_.next_value::<std::collections::HashMap<_, _>>()?
                            );
                        }
                    }
                }
                Ok(StreamMarketUpdateResponseV1 {
                    commodity: commodity__.unwrap_or_default(),
                    amount: amount__.unwrap_or_default(),
                    class: class__.unwrap_or_default(),
                    code: code__.unwrap_or_default(),
                    exchange: exchange__.unwrap_or_default(),
                    sequence_id: sequence_id__.unwrap_or_default(),
                    id: id__.unwrap_or_default(),
                    price: price__.unwrap_or_default(),
                    ts_exchange: ts_exchange__,
                    ts_collection: ts_collection__,
                    ts_event: ts_event__,
                    update_type: update_type__.unwrap_or_default(),
                    snapshot: snapshot__,
                    additional_properties: additional_properties__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamMarketUpdateResponseV1", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for stream_market_update_response_v1::Snapshot {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.asks.is_empty() {
            len += 1;
        }
        if !self.bids.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamMarketUpdateResponseV1.Snapshot", len)?;
        if !self.asks.is_empty() {
            struct_ser.serialize_field("asks", &self.asks)?;
        }
        if !self.bids.is_empty() {
            struct_ser.serialize_field("bids", &self.bids)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for stream_market_update_response_v1::Snapshot {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "asks",
            "bids",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Asks,
            Bids,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "asks" => Ok(GeneratedField::Asks),
                            "bids" => Ok(GeneratedField::Bids),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = stream_market_update_response_v1::Snapshot;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamMarketUpdateResponseV1.Snapshot")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<stream_market_update_response_v1::Snapshot, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut asks__ = None;
                let mut bids__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Asks => {
                            if asks__.is_some() {
                                return Err(serde::de::Error::duplicate_field("asks"));
                            }
                            asks__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Bids => {
                            if bids__.is_some() {
                                return Err(serde::de::Error::duplicate_field("bids"));
                            }
                            bids__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(stream_market_update_response_v1::Snapshot {
                    asks: asks__.unwrap_or_default(),
                    bids: bids__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamMarketUpdateResponseV1.Snapshot", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for stream_market_update_response_v1::snapshot::Order {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.amount != 0. {
            len += 1;
        }
        if self.price != 0. {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamMarketUpdateResponseV1.Snapshot.Order", len)?;
        if self.amount != 0. {
            struct_ser.serialize_field("amount", &self.amount)?;
        }
        if self.price != 0. {
            struct_ser.serialize_field("price", &self.price)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for stream_market_update_response_v1::snapshot::Order {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "amount",
            "price",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Amount,
            Price,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "amount" => Ok(GeneratedField::Amount),
                            "price" => Ok(GeneratedField::Price),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = stream_market_update_response_v1::snapshot::Order;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamMarketUpdateResponseV1.Snapshot.Order")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<stream_market_update_response_v1::snapshot::Order, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut amount__ = None;
                let mut price__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Amount => {
                            if amount__.is_some() {
                                return Err(serde::de::Error::duplicate_field("amount"));
                            }
                            amount__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Price => {
                            if price__.is_some() {
                                return Err(serde::de::Error::duplicate_field("price"));
                            }
                            price__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                    }
                }
                Ok(stream_market_update_response_v1::snapshot::Order {
                    amount: amount__.unwrap_or_default(),
                    price: price__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamMarketUpdateResponseV1.Snapshot.Order", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for stream_market_update_response_v1::StreamMarketUpdateType {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unknown => "UNKNOWN",
            Self::TradeBuy => "TRADE_BUY",
            Self::TradeSell => "TRADE_SELL",
            Self::TradeUnknown => "TRADE_UNKNOWN",
            Self::BestAsk => "BEST_ASK",
            Self::BestBid => "BEST_BID",
            Self::UpdatedAsk => "UPDATED_ASK",
            Self::UpdatedBid => "UPDATED_BID",
            Self::Snapshot => "SNAPSHOT",
            Self::ForceSnapshot => "FORCE_SNAPSHOT",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for stream_market_update_response_v1::StreamMarketUpdateType {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "UNKNOWN",
            "TRADE_BUY",
            "TRADE_SELL",
            "TRADE_UNKNOWN",
            "BEST_ASK",
            "BEST_BID",
            "UPDATED_ASK",
            "UPDATED_BID",
            "SNAPSHOT",
            "FORCE_SNAPSHOT",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = stream_market_update_response_v1::StreamMarketUpdateType;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(formatter, "expected one of: {:?}", &FIELDS)
            }

            fn visit_i64<E>(self, v: i64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Signed(v), &self)
                    })
            }

            fn visit_u64<E>(self, v: u64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Unsigned(v), &self)
                    })
            }

            fn visit_str<E>(self, value: &str) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                match value {
                    "UNKNOWN" => Ok(stream_market_update_response_v1::StreamMarketUpdateType::Unknown),
                    "TRADE_BUY" => Ok(stream_market_update_response_v1::StreamMarketUpdateType::TradeBuy),
                    "TRADE_SELL" => Ok(stream_market_update_response_v1::StreamMarketUpdateType::TradeSell),
                    "TRADE_UNKNOWN" => Ok(stream_market_update_response_v1::StreamMarketUpdateType::TradeUnknown),
                    "BEST_ASK" => Ok(stream_market_update_response_v1::StreamMarketUpdateType::BestAsk),
                    "BEST_BID" => Ok(stream_market_update_response_v1::StreamMarketUpdateType::BestBid),
                    "UPDATED_ASK" => Ok(stream_market_update_response_v1::StreamMarketUpdateType::UpdatedAsk),
                    "UPDATED_BID" => Ok(stream_market_update_response_v1::StreamMarketUpdateType::UpdatedBid),
                    "SNAPSHOT" => Ok(stream_market_update_response_v1::StreamMarketUpdateType::Snapshot),
                    "FORCE_SNAPSHOT" => Ok(stream_market_update_response_v1::StreamMarketUpdateType::ForceSnapshot),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for StreamOrderBookL2ReplayRequestV1 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.instrument_criteria.is_some() {
            len += 1;
        }
        if self.interval.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamOrderBookL2ReplayRequestV1", len)?;
        if let Some(v) = self.instrument_criteria.as_ref() {
            struct_ser.serialize_field("instrumentCriteria", v)?;
        }
        if let Some(v) = self.interval.as_ref() {
            struct_ser.serialize_field("interval", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamOrderBookL2ReplayRequestV1 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "instrument_criteria",
            "instrumentCriteria",
            "interval",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            InstrumentCriteria,
            Interval,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "instrumentCriteria" | "instrument_criteria" => Ok(GeneratedField::InstrumentCriteria),
                            "interval" => Ok(GeneratedField::Interval),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamOrderBookL2ReplayRequestV1;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamOrderBookL2ReplayRequestV1")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamOrderBookL2ReplayRequestV1, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut instrument_criteria__ = None;
                let mut interval__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::InstrumentCriteria => {
                            if instrument_criteria__.is_some() {
                                return Err(serde::de::Error::duplicate_field("instrumentCriteria"));
                            }
                            instrument_criteria__ = map_.next_value()?;
                        }
                        GeneratedField::Interval => {
                            if interval__.is_some() {
                                return Err(serde::de::Error::duplicate_field("interval"));
                            }
                            interval__ = map_.next_value()?;
                        }
                    }
                }
                Ok(StreamOrderBookL2ReplayRequestV1 {
                    instrument_criteria: instrument_criteria__,
                    interval: interval__,
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamOrderBookL2ReplayRequestV1", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamOrderBookL2RequestV1 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.instrument_criteria.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamOrderBookL2RequestV1", len)?;
        if let Some(v) = self.instrument_criteria.as_ref() {
            struct_ser.serialize_field("instrumentCriteria", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamOrderBookL2RequestV1 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "instrument_criteria",
            "instrumentCriteria",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            InstrumentCriteria,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "instrumentCriteria" | "instrument_criteria" => Ok(GeneratedField::InstrumentCriteria),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamOrderBookL2RequestV1;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamOrderBookL2RequestV1")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamOrderBookL2RequestV1, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut instrument_criteria__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::InstrumentCriteria => {
                            if instrument_criteria__.is_some() {
                                return Err(serde::de::Error::duplicate_field("instrumentCriteria"));
                            }
                            instrument_criteria__ = map_.next_value()?;
                        }
                    }
                }
                Ok(StreamOrderBookL2RequestV1 {
                    instrument_criteria: instrument_criteria__,
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamOrderBookL2RequestV1", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamOrderBookL2ResponseV1 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.class.is_empty() {
            len += 1;
        }
        if !self.code.is_empty() {
            len += 1;
        }
        if !self.exchange.is_empty() {
            len += 1;
        }
        if !self.sequence_id.is_empty() {
            len += 1;
        }
        if self.update_type != 0 {
            len += 1;
        }
        if !self.asks.is_empty() {
            len += 1;
        }
        if !self.bids.is_empty() {
            len += 1;
        }
        if self.ts_exchange.is_some() {
            len += 1;
        }
        if self.ts_collection.is_some() {
            len += 1;
        }
        if self.ts_event.is_some() {
            len += 1;
        }
        if !self.additional_properties.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamOrderBookL2ResponseV1", len)?;
        if !self.class.is_empty() {
            struct_ser.serialize_field("class", &self.class)?;
        }
        if !self.code.is_empty() {
            struct_ser.serialize_field("code", &self.code)?;
        }
        if !self.exchange.is_empty() {
            struct_ser.serialize_field("exchange", &self.exchange)?;
        }
        if !self.sequence_id.is_empty() {
            struct_ser.serialize_field("sequenceId", &self.sequence_id)?;
        }
        if self.update_type != 0 {
            let v = StreamOrderBookL2UpdateType::try_from(self.update_type)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.update_type)))?;
            struct_ser.serialize_field("updateType", &v)?;
        }
        if !self.asks.is_empty() {
            struct_ser.serialize_field("asks", &self.asks)?;
        }
        if !self.bids.is_empty() {
            struct_ser.serialize_field("bids", &self.bids)?;
        }
        if let Some(v) = self.ts_exchange.as_ref() {
            struct_ser.serialize_field("tsExchange", v)?;
        }
        if let Some(v) = self.ts_collection.as_ref() {
            struct_ser.serialize_field("tsCollection", v)?;
        }
        if let Some(v) = self.ts_event.as_ref() {
            struct_ser.serialize_field("tsEvent", v)?;
        }
        if !self.additional_properties.is_empty() {
            struct_ser.serialize_field("additionalProperties", &self.additional_properties)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamOrderBookL2ResponseV1 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "class",
            "code",
            "exchange",
            "sequence_id",
            "sequenceId",
            "update_type",
            "updateType",
            "asks",
            "bids",
            "ts_exchange",
            "tsExchange",
            "ts_collection",
            "tsCollection",
            "ts_event",
            "tsEvent",
            "additional_properties",
            "additionalProperties",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Class,
            Code,
            Exchange,
            SequenceId,
            UpdateType,
            Asks,
            Bids,
            TsExchange,
            TsCollection,
            TsEvent,
            AdditionalProperties,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "class" => Ok(GeneratedField::Class),
                            "code" => Ok(GeneratedField::Code),
                            "exchange" => Ok(GeneratedField::Exchange),
                            "sequenceId" | "sequence_id" => Ok(GeneratedField::SequenceId),
                            "updateType" | "update_type" => Ok(GeneratedField::UpdateType),
                            "asks" => Ok(GeneratedField::Asks),
                            "bids" => Ok(GeneratedField::Bids),
                            "tsExchange" | "ts_exchange" => Ok(GeneratedField::TsExchange),
                            "tsCollection" | "ts_collection" => Ok(GeneratedField::TsCollection),
                            "tsEvent" | "ts_event" => Ok(GeneratedField::TsEvent),
                            "additionalProperties" | "additional_properties" => Ok(GeneratedField::AdditionalProperties),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamOrderBookL2ResponseV1;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamOrderBookL2ResponseV1")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamOrderBookL2ResponseV1, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut class__ = None;
                let mut code__ = None;
                let mut exchange__ = None;
                let mut sequence_id__ = None;
                let mut update_type__ = None;
                let mut asks__ = None;
                let mut bids__ = None;
                let mut ts_exchange__ = None;
                let mut ts_collection__ = None;
                let mut ts_event__ = None;
                let mut additional_properties__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Class => {
                            if class__.is_some() {
                                return Err(serde::de::Error::duplicate_field("class"));
                            }
                            class__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Code => {
                            if code__.is_some() {
                                return Err(serde::de::Error::duplicate_field("code"));
                            }
                            code__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Exchange => {
                            if exchange__.is_some() {
                                return Err(serde::de::Error::duplicate_field("exchange"));
                            }
                            exchange__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SequenceId => {
                            if sequence_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sequenceId"));
                            }
                            sequence_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::UpdateType => {
                            if update_type__.is_some() {
                                return Err(serde::de::Error::duplicate_field("updateType"));
                            }
                            update_type__ = Some(map_.next_value::<StreamOrderBookL2UpdateType>()? as i32);
                        }
                        GeneratedField::Asks => {
                            if asks__.is_some() {
                                return Err(serde::de::Error::duplicate_field("asks"));
                            }
                            asks__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Bids => {
                            if bids__.is_some() {
                                return Err(serde::de::Error::duplicate_field("bids"));
                            }
                            bids__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TsExchange => {
                            if ts_exchange__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tsExchange"));
                            }
                            ts_exchange__ = map_.next_value()?;
                        }
                        GeneratedField::TsCollection => {
                            if ts_collection__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tsCollection"));
                            }
                            ts_collection__ = map_.next_value()?;
                        }
                        GeneratedField::TsEvent => {
                            if ts_event__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tsEvent"));
                            }
                            ts_event__ = map_.next_value()?;
                        }
                        GeneratedField::AdditionalProperties => {
                            if additional_properties__.is_some() {
                                return Err(serde::de::Error::duplicate_field("additionalProperties"));
                            }
                            additional_properties__ = Some(
                                map_.next_value::<std::collections::HashMap<_, _>>()?
                            );
                        }
                    }
                }
                Ok(StreamOrderBookL2ResponseV1 {
                    class: class__.unwrap_or_default(),
                    code: code__.unwrap_or_default(),
                    exchange: exchange__.unwrap_or_default(),
                    sequence_id: sequence_id__.unwrap_or_default(),
                    update_type: update_type__.unwrap_or_default(),
                    asks: asks__.unwrap_or_default(),
                    bids: bids__.unwrap_or_default(),
                    ts_exchange: ts_exchange__,
                    ts_collection: ts_collection__,
                    ts_event: ts_event__,
                    additional_properties: additional_properties__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamOrderBookL2ResponseV1", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamOrderBookL2UpdateType {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unknown => "UNKNOWN",
            Self::Snapshot => "SNAPSHOT",
            Self::Update => "UPDATE",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for StreamOrderBookL2UpdateType {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "UNKNOWN",
            "SNAPSHOT",
            "UPDATE",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamOrderBookL2UpdateType;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(formatter, "expected one of: {:?}", &FIELDS)
            }

            fn visit_i64<E>(self, v: i64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Signed(v), &self)
                    })
            }

            fn visit_u64<E>(self, v: u64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Unsigned(v), &self)
                    })
            }

            fn visit_str<E>(self, value: &str) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                match value {
                    "UNKNOWN" => Ok(StreamOrderBookL2UpdateType::Unknown),
                    "SNAPSHOT" => Ok(StreamOrderBookL2UpdateType::Snapshot),
                    "UPDATE" => Ok(StreamOrderBookL2UpdateType::Update),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for StreamStakingRatesServiceRequestV1 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.index_code.is_empty() {
            len += 1;
        }
        if !self.commodities.is_empty() {
            len += 1;
        }
        if self.interval.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamStakingRatesServiceRequestV1", len)?;
        if !self.index_code.is_empty() {
            struct_ser.serialize_field("indexCode", &self.index_code)?;
        }
        if !self.commodities.is_empty() {
            let v = self.commodities.iter().cloned().map(|v| {
                StreamIndexCommodity::try_from(v)
                    .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", v)))
                }).collect::<std::result::Result<Vec<_>, _>>()?;
            struct_ser.serialize_field("commodities", &v)?;
        }
        if let Some(v) = self.interval.as_ref() {
            struct_ser.serialize_field("interval", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamStakingRatesServiceRequestV1 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "index_code",
            "indexCode",
            "commodities",
            "interval",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            IndexCode,
            Commodities,
            Interval,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "indexCode" | "index_code" => Ok(GeneratedField::IndexCode),
                            "commodities" => Ok(GeneratedField::Commodities),
                            "interval" => Ok(GeneratedField::Interval),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamStakingRatesServiceRequestV1;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamStakingRatesServiceRequestV1")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamStakingRatesServiceRequestV1, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut index_code__ = None;
                let mut commodities__ = None;
                let mut interval__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::IndexCode => {
                            if index_code__.is_some() {
                                return Err(serde::de::Error::duplicate_field("indexCode"));
                            }
                            index_code__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Commodities => {
                            if commodities__.is_some() {
                                return Err(serde::de::Error::duplicate_field("commodities"));
                            }
                            commodities__ = Some(map_.next_value::<Vec<StreamIndexCommodity>>()?.into_iter().map(|x| x as i32).collect());
                        }
                        GeneratedField::Interval => {
                            if interval__.is_some() {
                                return Err(serde::de::Error::duplicate_field("interval"));
                            }
                            interval__ = map_.next_value()?;
                        }
                    }
                }
                Ok(StreamStakingRatesServiceRequestV1 {
                    index_code: index_code__.unwrap_or_default(),
                    commodities: commodities__.unwrap_or_default(),
                    interval: interval__,
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamStakingRatesServiceRequestV1", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamStakingRatesServiceResponseV1 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.index_code.is_empty() {
            len += 1;
        }
        if self.commodity != 0 {
            len += 1;
        }
        if self.interval.is_some() {
            len += 1;
        }
        if self.composition.is_some() {
            len += 1;
        }
        if self.price != 0. {
            len += 1;
        }
        if self.ts_event.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamStakingRatesServiceResponseV1", len)?;
        if !self.index_code.is_empty() {
            struct_ser.serialize_field("indexCode", &self.index_code)?;
        }
        if self.commodity != 0 {
            let v = StreamIndexCommodity::try_from(self.commodity)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.commodity)))?;
            struct_ser.serialize_field("commodity", &v)?;
        }
        if let Some(v) = self.interval.as_ref() {
            struct_ser.serialize_field("interval", v)?;
        }
        if let Some(v) = self.composition.as_ref() {
            struct_ser.serialize_field("composition", v)?;
        }
        if self.price != 0. {
            struct_ser.serialize_field("price", &self.price)?;
        }
        if let Some(v) = self.ts_event.as_ref() {
            struct_ser.serialize_field("tsEvent", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamStakingRatesServiceResponseV1 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "index_code",
            "indexCode",
            "commodity",
            "interval",
            "composition",
            "price",
            "ts_event",
            "tsEvent",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            IndexCode,
            Commodity,
            Interval,
            Composition,
            Price,
            TsEvent,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "indexCode" | "index_code" => Ok(GeneratedField::IndexCode),
                            "commodity" => Ok(GeneratedField::Commodity),
                            "interval" => Ok(GeneratedField::Interval),
                            "composition" => Ok(GeneratedField::Composition),
                            "price" => Ok(GeneratedField::Price),
                            "tsEvent" | "ts_event" => Ok(GeneratedField::TsEvent),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamStakingRatesServiceResponseV1;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamStakingRatesServiceResponseV1")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamStakingRatesServiceResponseV1, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut index_code__ = None;
                let mut commodity__ = None;
                let mut interval__ = None;
                let mut composition__ = None;
                let mut price__ = None;
                let mut ts_event__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::IndexCode => {
                            if index_code__.is_some() {
                                return Err(serde::de::Error::duplicate_field("indexCode"));
                            }
                            index_code__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Commodity => {
                            if commodity__.is_some() {
                                return Err(serde::de::Error::duplicate_field("commodity"));
                            }
                            commodity__ = Some(map_.next_value::<StreamIndexCommodity>()? as i32);
                        }
                        GeneratedField::Interval => {
                            if interval__.is_some() {
                                return Err(serde::de::Error::duplicate_field("interval"));
                            }
                            interval__ = map_.next_value()?;
                        }
                        GeneratedField::Composition => {
                            if composition__.is_some() {
                                return Err(serde::de::Error::duplicate_field("composition"));
                            }
                            composition__ = map_.next_value()?;
                        }
                        GeneratedField::Price => {
                            if price__.is_some() {
                                return Err(serde::de::Error::duplicate_field("price"));
                            }
                            price__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::TsEvent => {
                            if ts_event__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tsEvent"));
                            }
                            ts_event__ = map_.next_value()?;
                        }
                    }
                }
                Ok(StreamStakingRatesServiceResponseV1 {
                    index_code: index_code__.unwrap_or_default(),
                    commodity: commodity__.unwrap_or_default(),
                    interval: interval__,
                    composition: composition__,
                    price: price__.unwrap_or_default(),
                    ts_event: ts_event__,
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamStakingRatesServiceResponseV1", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamTradesRequestV1 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.instrument_criteria.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamTradesRequestV1", len)?;
        if let Some(v) = self.instrument_criteria.as_ref() {
            struct_ser.serialize_field("instrumentCriteria", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamTradesRequestV1 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "instrument_criteria",
            "instrumentCriteria",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            InstrumentCriteria,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "instrumentCriteria" | "instrument_criteria" => Ok(GeneratedField::InstrumentCriteria),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamTradesRequestV1;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamTradesRequestV1")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamTradesRequestV1, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut instrument_criteria__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::InstrumentCriteria => {
                            if instrument_criteria__.is_some() {
                                return Err(serde::de::Error::duplicate_field("instrumentCriteria"));
                            }
                            instrument_criteria__ = map_.next_value()?;
                        }
                    }
                }
                Ok(StreamTradesRequestV1 {
                    instrument_criteria: instrument_criteria__,
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamTradesRequestV1", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StreamTradesResponseV1 {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.additional_properties.is_empty() {
            len += 1;
        }
        if self.amount != 0. {
            len += 1;
        }
        if !self.class.is_empty() {
            len += 1;
        }
        if !self.code.is_empty() {
            len += 1;
        }
        if !self.exchange.is_empty() {
            len += 1;
        }
        if !self.sequence_id.is_empty() {
            len += 1;
        }
        if !self.id.is_empty() {
            len += 1;
        }
        if self.price != 0. {
            len += 1;
        }
        if self.side != 0 {
            len += 1;
        }
        if self.ts_exchange.is_some() {
            len += 1;
        }
        if self.ts_collection.is_some() {
            len += 1;
        }
        if self.ts_event.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.StreamTradesResponseV1", len)?;
        if !self.additional_properties.is_empty() {
            struct_ser.serialize_field("additionalProperties", &self.additional_properties)?;
        }
        if self.amount != 0. {
            struct_ser.serialize_field("amount", &self.amount)?;
        }
        if !self.class.is_empty() {
            struct_ser.serialize_field("class", &self.class)?;
        }
        if !self.code.is_empty() {
            struct_ser.serialize_field("code", &self.code)?;
        }
        if !self.exchange.is_empty() {
            struct_ser.serialize_field("exchange", &self.exchange)?;
        }
        if !self.sequence_id.is_empty() {
            struct_ser.serialize_field("sequenceId", &self.sequence_id)?;
        }
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if self.price != 0. {
            struct_ser.serialize_field("price", &self.price)?;
        }
        if self.side != 0 {
            let v = stream_trades_response_v1::TradeSide::try_from(self.side)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.side)))?;
            struct_ser.serialize_field("side", &v)?;
        }
        if let Some(v) = self.ts_exchange.as_ref() {
            struct_ser.serialize_field("tsExchange", v)?;
        }
        if let Some(v) = self.ts_collection.as_ref() {
            struct_ser.serialize_field("tsCollection", v)?;
        }
        if let Some(v) = self.ts_event.as_ref() {
            struct_ser.serialize_field("tsEvent", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StreamTradesResponseV1 {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "additional_properties",
            "additionalProperties",
            "amount",
            "class",
            "code",
            "exchange",
            "sequence_id",
            "sequenceId",
            "id",
            "price",
            "side",
            "ts_exchange",
            "tsExchange",
            "ts_collection",
            "tsCollection",
            "ts_event",
            "tsEvent",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            AdditionalProperties,
            Amount,
            Class,
            Code,
            Exchange,
            SequenceId,
            Id,
            Price,
            Side,
            TsExchange,
            TsCollection,
            TsEvent,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "additionalProperties" | "additional_properties" => Ok(GeneratedField::AdditionalProperties),
                            "amount" => Ok(GeneratedField::Amount),
                            "class" => Ok(GeneratedField::Class),
                            "code" => Ok(GeneratedField::Code),
                            "exchange" => Ok(GeneratedField::Exchange),
                            "sequenceId" | "sequence_id" => Ok(GeneratedField::SequenceId),
                            "id" => Ok(GeneratedField::Id),
                            "price" => Ok(GeneratedField::Price),
                            "side" => Ok(GeneratedField::Side),
                            "tsExchange" | "ts_exchange" => Ok(GeneratedField::TsExchange),
                            "tsCollection" | "ts_collection" => Ok(GeneratedField::TsCollection),
                            "tsEvent" | "ts_event" => Ok(GeneratedField::TsEvent),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StreamTradesResponseV1;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.StreamTradesResponseV1")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StreamTradesResponseV1, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut additional_properties__ = None;
                let mut amount__ = None;
                let mut class__ = None;
                let mut code__ = None;
                let mut exchange__ = None;
                let mut sequence_id__ = None;
                let mut id__ = None;
                let mut price__ = None;
                let mut side__ = None;
                let mut ts_exchange__ = None;
                let mut ts_collection__ = None;
                let mut ts_event__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::AdditionalProperties => {
                            if additional_properties__.is_some() {
                                return Err(serde::de::Error::duplicate_field("additionalProperties"));
                            }
                            additional_properties__ = Some(
                                map_.next_value::<std::collections::HashMap<_, _>>()?
                            );
                        }
                        GeneratedField::Amount => {
                            if amount__.is_some() {
                                return Err(serde::de::Error::duplicate_field("amount"));
                            }
                            amount__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Class => {
                            if class__.is_some() {
                                return Err(serde::de::Error::duplicate_field("class"));
                            }
                            class__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Code => {
                            if code__.is_some() {
                                return Err(serde::de::Error::duplicate_field("code"));
                            }
                            code__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Exchange => {
                            if exchange__.is_some() {
                                return Err(serde::de::Error::duplicate_field("exchange"));
                            }
                            exchange__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SequenceId => {
                            if sequence_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sequenceId"));
                            }
                            sequence_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Price => {
                            if price__.is_some() {
                                return Err(serde::de::Error::duplicate_field("price"));
                            }
                            price__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Side => {
                            if side__.is_some() {
                                return Err(serde::de::Error::duplicate_field("side"));
                            }
                            side__ = Some(map_.next_value::<stream_trades_response_v1::TradeSide>()? as i32);
                        }
                        GeneratedField::TsExchange => {
                            if ts_exchange__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tsExchange"));
                            }
                            ts_exchange__ = map_.next_value()?;
                        }
                        GeneratedField::TsCollection => {
                            if ts_collection__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tsCollection"));
                            }
                            ts_collection__ = map_.next_value()?;
                        }
                        GeneratedField::TsEvent => {
                            if ts_event__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tsEvent"));
                            }
                            ts_event__ = map_.next_value()?;
                        }
                    }
                }
                Ok(StreamTradesResponseV1 {
                    additional_properties: additional_properties__.unwrap_or_default(),
                    amount: amount__.unwrap_or_default(),
                    class: class__.unwrap_or_default(),
                    code: code__.unwrap_or_default(),
                    exchange: exchange__.unwrap_or_default(),
                    sequence_id: sequence_id__.unwrap_or_default(),
                    id: id__.unwrap_or_default(),
                    price: price__.unwrap_or_default(),
                    side: side__.unwrap_or_default(),
                    ts_exchange: ts_exchange__,
                    ts_collection: ts_collection__,
                    ts_event: ts_event__,
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.StreamTradesResponseV1", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for stream_trades_response_v1::TradeSide {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unknown => "UNKNOWN",
            Self::Buy => "BUY",
            Self::Sell => "SELL",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for stream_trades_response_v1::TradeSide {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "UNKNOWN",
            "BUY",
            "SELL",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = stream_trades_response_v1::TradeSide;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(formatter, "expected one of: {:?}", &FIELDS)
            }

            fn visit_i64<E>(self, v: i64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Signed(v), &self)
                    })
            }

            fn visit_u64<E>(self, v: u64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Unsigned(v), &self)
                    })
            }

            fn visit_str<E>(self, value: &str) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                match value {
                    "UNKNOWN" => Ok(stream_trades_response_v1::TradeSide::Unknown),
                    "BUY" => Ok(stream_trades_response_v1::TradeSide::Buy),
                    "SELL" => Ok(stream_trades_response_v1::TradeSide::Sell),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for TimestampValue {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.value.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.TimestampValue", len)?;
        if let Some(v) = self.value.as_ref() {
            struct_ser.serialize_field("value", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for TimestampValue {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "value",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Value,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "value" => Ok(GeneratedField::Value),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = TimestampValue;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.TimestampValue")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<TimestampValue, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut value__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Value => {
                            if value__.is_some() {
                                return Err(serde::de::Error::duplicate_field("value"));
                            }
                            value__ = map_.next_value()?;
                        }
                    }
                }
                Ok(TimestampValue {
                    value: value__,
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.TimestampValue", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for VerifierContract {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.template_id.is_empty() {
            len += 1;
        }
        if !self.contract_id.is_empty() {
            len += 1;
        }
        if !self.created_event_blob.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.VerifierContract", len)?;
        if !self.template_id.is_empty() {
            struct_ser.serialize_field("templateId", &self.template_id)?;
        }
        if !self.contract_id.is_empty() {
            struct_ser.serialize_field("contractId", &self.contract_id)?;
        }
        if !self.created_event_blob.is_empty() {
            struct_ser.serialize_field("createdEventBlob", &self.created_event_blob)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for VerifierContract {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "templateId",
            "contractId",
            "createdEventBlob",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            TemplateId,
            ContractId,
            CreatedEventBlob,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "templateId" => Ok(GeneratedField::TemplateId),
                            "contractId" => Ok(GeneratedField::ContractId),
                            "createdEventBlob" => Ok(GeneratedField::CreatedEventBlob),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = VerifierContract;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.VerifierContract")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<VerifierContract, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut template_id__ = None;
                let mut contract_id__ = None;
                let mut created_event_blob__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::TemplateId => {
                            if template_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("templateId"));
                            }
                            template_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ContractId => {
                            if contract_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("contractId"));
                            }
                            contract_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CreatedEventBlob => {
                            if created_event_blob__.is_some() {
                                return Err(serde::de::Error::duplicate_field("createdEventBlob"));
                            }
                            created_event_blob__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(VerifierContract {
                    template_id: template_id__.unwrap_or_default(),
                    contract_id: contract_id__.unwrap_or_default(),
                    created_event_blob: created_event_blob__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.VerifierContract", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for Window {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.start_time.is_some() {
            len += 1;
        }
        if self.end_time.is_some() {
            len += 1;
        }
        if self.duration.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("kaikosdk.Window", len)?;
        if let Some(v) = self.start_time.as_ref() {
            struct_ser.serialize_field("startTime", v)?;
        }
        if let Some(v) = self.end_time.as_ref() {
            struct_ser.serialize_field("endTime", v)?;
        }
        if let Some(v) = self.duration.as_ref() {
            struct_ser.serialize_field("duration", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for Window {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "start_time",
            "startTime",
            "end_time",
            "endTime",
            "duration",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            StartTime,
            EndTime,
            Duration,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "startTime" | "start_time" => Ok(GeneratedField::StartTime),
                            "endTime" | "end_time" => Ok(GeneratedField::EndTime),
                            "duration" => Ok(GeneratedField::Duration),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = Window;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct kaikosdk.Window")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<Window, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut start_time__ = None;
                let mut end_time__ = None;
                let mut duration__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::StartTime => {
                            if start_time__.is_some() {
                                return Err(serde::de::Error::duplicate_field("startTime"));
                            }
                            start_time__ = map_.next_value()?;
                        }
                        GeneratedField::EndTime => {
                            if end_time__.is_some() {
                                return Err(serde::de::Error::duplicate_field("endTime"));
                            }
                            end_time__ = map_.next_value()?;
                        }
                        GeneratedField::Duration => {
                            if duration__.is_some() {
                                return Err(serde::de::Error::duplicate_field("duration"));
                            }
                            duration__ = map_.next_value()?;
                        }
                    }
                }
                Ok(Window {
                    start_time: start_time__,
                    end_time: end_time__,
                    duration: duration__,
                })
            }
        }
        deserializer.deserialize_struct("kaikosdk.Window", FIELDS, GeneratedVisitor)
    }
}
