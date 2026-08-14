use crate::error::{MdForgeError, Result};
use crate::models::Segment;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackingUnit {
    pub block_indices: Vec<usize>,
    pub token_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackedPart {
    pub unit_indices: Vec<usize>,
    pub token_count: usize,
}

pub fn pack_units(units: &[PackingUnit], token_limit: usize) -> Result<Vec<PackedPart>> {
    let mut parts = Vec::new();
    let mut current_indices = Vec::new();
    let mut current_tokens = 0usize;

    if token_limit == 0 {
        return Err(MdForgeError::InvalidConfig(
            "token limit must be greater than zero".to_owned(),
        ));
    }

    for (index, unit) in units.iter().enumerate() {
        if unit.token_count > token_limit {
            return Err(MdForgeError::TokenLimitExceeded {
                actual: unit.token_count,
                limit: token_limit,
            });
        }
        if !current_indices.is_empty() && current_tokens + unit.token_count > token_limit {
            parts.push(PackedPart {
                unit_indices: std::mem::take(&mut current_indices),
                token_count: current_tokens,
            });

            current_tokens = 0;
        }

        current_indices.push(index);
        current_tokens += unit.token_count;
    }

    if !current_indices.is_empty() {
        parts.push(PackedPart {
            unit_indices: current_indices,
            token_count: current_tokens,
        });
    }

    Ok(parts)
}

pub fn build_segment_packing_units(segments: &[Segment]) -> Vec<PackingUnit> {
    segments
        .iter()
        .enumerate()
        .map(|(index, segment)| PackingUnit {
            block_indices: vec![index],
            token_count: segment.token_count,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packs_units_without_exceeding_limit() {
        let units = vec![
            PackingUnit {
                block_indices: vec![0],
                token_count: 4,
            },
            PackingUnit {
                block_indices: vec![1],
                token_count: 3,
            },
            PackingUnit {
                block_indices: vec![2],
                token_count: 5,
            },
        ];

        let parts = pack_units(&units, 7).unwrap();

        assert_eq!(parts.len(), 2);
        assert_eq!(parts[0].unit_indices, vec![0, 1]);
        assert_eq!(parts[0].token_count, 7);
        assert_eq!(parts[1].unit_indices, vec![2]);
        assert_eq!(parts[1].token_count, 5);
    }

    #[test]
    fn preserves_unit_order_across_parts() {
        let units = vec![
            PackingUnit {
                block_indices: vec![0],
                token_count: 4,
            },
            PackingUnit {
                block_indices: vec![1],
                token_count: 4,
            },
            PackingUnit {
                block_indices: vec![2],
                token_count: 4,
            },
        ];

        let parts = pack_units(&units, 5).unwrap();

        let flattened = parts
            .iter()
            .flat_map(|part| part.unit_indices.iter().copied())
            .collect::<Vec<_>>();

        assert_eq!(flattened, vec![0, 1, 2]);
    }

    #[test]
    fn uses_residual_capacity_when_next_unit_fits() {
        let units = vec![
            PackingUnit {
                block_indices: vec![0],
                token_count: 6,
            },
            PackingUnit {
                block_indices: vec![1],
                token_count: 4,
            },
        ];

        let parts = pack_units(&units, 10).unwrap();

        assert_eq!(parts.len(), 1);
        assert_eq!(parts[0].token_count, 10);
    }

    #[test]
    fn rejects_unit_larger_than_token_limit() {
        let units = vec![PackingUnit {
            block_indices: vec![0],
            token_count: 11,
        }];

        let result = pack_units(&units, 10);

        assert!(matches!(
            result,
            Err(MdForgeError::TokenLimitExceeded {
                actual: 11,
                limit: 10,
            })
        ));
    }

    #[test]
    fn builds_units_from_segments() {
        let segments = vec![
            Segment {
                source_path: "a.md".into(),
                source_range: 0..10,
                token_count: 100,
                segment_index: 0,
                segment_count: 0,
            },
            Segment {
                source_path: "b.md".into(),
                source_range: 0..20,
                token_count: 200,
                segment_index: 0,
                segment_count: 0,
            },
        ];

        let units = build_segment_packing_units(&segments);

        assert_eq!(units.len(), 2);
        assert_eq!(units[0].block_indices, vec![0]);
        assert_eq!(units[0].token_count, 100);
        assert_eq!(units[1].block_indices, vec![1]);
        assert_eq!(units[1].token_count, 200);
    }

    #[test]
    fn rejects_zero_token_limit() {
        let result = pack_units(&[], 0);

        assert!(matches!(result, Err(MdForgeError::InvalidConfig(_))));
    }


}
