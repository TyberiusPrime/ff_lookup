# CIGAR operations

| Op | Description                          | Consumes Query | Consumes Reference |
|----|--------------------------------------|:-:|:-:|
| M  | Alignment match (can be = or X)      | Y | Y |
| =  | Sequence match                       | Y | Y |
| X  | Sequence mismatch                    | Y | Y |
| I  | Insertion to the reference           | Y |   |
| D  | Deletion from the reference          |   | Y |
| N  | Skipped region (e.g. intron)         |   | Y |
| S  | Soft clip (present in SEQ)           | Y |   |
| H  | Hard clip (not present in SEQ)       |   |   |
| P  | Padding (silent deletion from pad)   |   |   |
