# The machine in one page

The Fondaco machine is a positive spec: what is not stated does not exist.

**Parcels** are data. **Schemes** are computation. The **merchant** (your
program) owns every parcel; the runtime holds them in trust.

A scheme is a set of **dispatches** plus **precedences**. Precedences are
required by claims: two unordered dispatches may not both hold a private
claim on the same parcel. Extra precedences are allowed; omitted required
ones make the scheme ill-formed. Goldy **refuses** ill-formed schemes
rather than running them.

Claims:

- **Public** — read, concurrent
- **Private** — read-write, exclusive, inherits prior contents
- **Private-inaugural** — exclusive write, prior contents abandoned

Between adjacent dispatches sits a **gate**. There the runtime may
relocate, reclaim, or insert bookkeeping work. Inside a dispatch the
runtime is invisible (except at designed yield points).

An **exchange** is a stable relationship with a foreign subsystem. Binding
records it; each execution may publish a linear **claim** settled by
consume/discard (or `take`).

The **ledger** is the runtime's account of claims **across** schemes. The
**warehouse** bounds total parcel extent.

Goldy is *a* runtime for this machine: Slang scripts, one queue, fused
raster nodes, modern APIs only. The spec allows more than Goldy ships.
