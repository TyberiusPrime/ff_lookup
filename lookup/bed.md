# BED Format Reference

BED uses 0-based, half-open coordinates.

- start: inclusive
- end: exclusive

Example:

chr1 100 200

Represents bases 101-200 in 1-based notation.

## BED3

| Column | Name  | Description |
|--------|-------|-------------|
| 1 | chrom | Chromosome name |
| 2 | chromStart | 0-based start |
| 3 | chromEnd | End position (exclusive) |

## BED6

| Column | Name | Description |
|--------|------|-------------|
| 1 | chrom | Chromosome |
| 2 | chromStart | Start |
| 3 | chromEnd | End |
| 4 | name | Feature name |
| 5 | score | Integer score (0-1000) |
| 6 | strand | + or - |

## BED12

| Column | Name | Description |
|--------|------|-------------|
| 1 | chrom | Chromosome |
| 2 | chromStart | Start |
| 3 | chromEnd | End |
| 4 | name | Feature name |
| 5 | score | Score |
| 6 | strand | Strand |
| 7 | thickStart | CDS start |
| 8 | thickEnd | CDS end |
| 9 | itemRgb | RGB value |
| 10 | blockCount | Number of blocks |
| 11 | blockSizes | Comma-separated block lengths |
| 12 | blockStarts | Relative block starts |

## Coordinate Conventions

| Format | Coordinate System |
|--------|-------------------|
| BED | 0-based half-open |
| GFF/GTF | 1-based closed |
| SAM/BAM | 1-based |
| VCF | 1-based |

