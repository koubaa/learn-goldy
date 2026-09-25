# Reading a scheme figure

Start with [Figure conventions](../figure-conventions.md). Then:

1. Read the **left column** (recording). That is what the program wrote.
2. Color the claims. Same letter, different color = same parcel, new
   access.
3. Draw an edge when a later dispatch's claim conflicts with an earlier
   one on that letter (private vs anything, or inaugural that still needs
   a wait for a *later* reader — inaugural drops the edge *from* the prior
   owner).
4. Unordered remaining nodes may run concurrently.
5. Exchanges are triangles on the box, not extra nodes. The white circle
   is foreign.

Worked example: [Ekrano](./ekrano.md). Practice: redraw chapter 1's
[`add.svg`](../figures/add.svg) from the recording in
[Your first Goldy program](../beginner/first-program.md) without looking
at the right-hand graph. Then try
[Compute meets graphics](../intermediate/particles.md).
