# SAM flags

| Bit | Hex  | Description                                    |
|---:|-----:|------------------------------------------------|
|   1 | 0x1  | Template having multiple segments in sequencing |
|   2 | 0x2  | Each segment properly aligned per aligner      |
|   4 | 0x4  | Segment unmapped                                |
|   8 | 0x8  | Next segment in template unmapped               |
|  16 | 0x10 | SEQ being reverse complemented                  |
|  32 | 0x20 | SEQ of next segment in template rev. comp.      |
|  64 | 0x40 | First segment in template                       |
| 128 | 0x80 | Last segment in template                        |
| 256 | 0x100| Secondary alignment                             |
| 512 | 0x200| Not passing filters (QC fail)                   |
|1024 | 0x400| PCR or optical duplicate                        |
|2048 | 0x800| Supplementary alignment                         |
