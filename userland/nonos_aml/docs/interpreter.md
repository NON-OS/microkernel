# nonos_aml: the interpreter

This page covers reading a table, loading the namespace, running AML code,
and operation regions and fields.

## Reading a table

`Block::new` refuses a table whose length field or checksum is wrong, or
that is larger than the limit. `parse::load` reads its term list into an
`Arena`: one node per object, with its operands in grammar order. A method
body is kept as bytes (a `DEFERRED` node) and read by `parse::body` once
every table is loaded, because the bytes alone never say how many arguments
a call passes: only the called method definition, or an `External`, does.
The parser asks the namespace through the `Scopes` trait.

A name in a SuperName is never called, though the grammar allows a call
there: `CondRefOf(\_OSI)` names a method of one argument and passes none.

## Loading the namespace

`Aml::load_table` takes the DSDT first and only first, then SSDTs and PSDTs
in the order the XSDT lists them. Each table is parsed, kept with its arena,
and walked: every named object becomes an `Entry` of its `Kind`, with its
definition left in the arena for the interpreter. Field units are laid out
from their FieldList as they are made. An `If` at load time is evaluated by
the interpreter through `LoadExec` and only the branch it chooses is loaded;
any other load-time statement is handed to `LoadExec::run`.

The predefined objects (`\_GPE`, `\_PR`, `\_SB`, `\_SI`, `\_TZ`, `\_GL`,
`\_OS`, `\_OSI`, `\_REV`) exist before any table, so a table cannot define
its own in their place. A lone NameSeg is searched for in the current scope
and each scope above it; every other path is followed exactly; definitions
are never searched. A name defined twice keeps its first definition and is
noted; a container defined again over a container still has its TermList
loaded into the first, so nothing inside either is lost. Missing scopes,
parents and alias targets are noted, never guessed, and the notes are
bounded at 256.

## Running code

`Machine` is one evaluation. `evaluate(aml, id, args)` runs a method, reads
a Name, or returns a reference to any other object; `load_table` loads a
table running its load-time code. Everything an evaluation spends is
counted against `ExecLimits` (2 M steps, 24 nested calls, 8 MiB made, 10 s
of Sleep, Stall and timed waits by default): a method that loops, recurses,
allocates or waits without end stops with a `Fault` naming the table and
offset, and the mutexes it held are released.

- Integers are 64 bits, or 32 when the revision of the DSDT is below 2.
- Arguments are copied in; a reference passed by RefOf is written through.
  A Store to a Name converts to the type of the Name and a buffer keeps its
  length; CopyObject replaces. What a method defines is removed when it
  returns, and the generation changes of its slot, so a reference kept past
  that is stale, not dangling.
- Mutexes belong to one evaluation, nest, and are taken only in rising sync
  level order; serialized methods take their own. A wait that nothing in
  the evaluation could end is a fault, not a hang.
- Notify is queued (64 deep, overflow counted) for the capsule; Sleep,
  Stall, Timer, Debug and Fatal go to the `Host`.
- \_OS, \_OSI and \_REV answer from a `Personality` ([the platform interface](platform.md)).

## Regions and fields

Every register access goes through the `Host`: `region_read` and
`region_write` for SystemMemory, SystemIO, PCI_Config, EmbeddedControl and
SystemCMOS; `transaction` for SMBus, IPMI, GenericSerialBus and PCC fields,
whose data buffer goes in and whose response comes back in the source
buffer; `gpio` for pins named by the Connection of a field; `table` for
DataTableRegion (read from the copy of the platform, never written) and
LoadTable; `lock_word` and `lock_released` for the FACS Global Lock.

- A field takes one access per access-width unit it touches. AnyAcc takes
  the narrowest naturally aligned width up to eight bytes that holds the
  field in one access; embedded controller and CMOS fields are read by
  bytes. A partial unit is written by the UpdateRule of the field; the written
  word is cut to the access width. A field wider than an integer reads as a
  buffer. An access past the end of the region is a fault.
- IndexField writes the byte offset to its index field, then moves the data
  field. BankField writes its bank value before each access. A Lock field,
  and Acquire(\_GL), hold the Global Lock (pending marked, firmware waited
  for by polling under the time budget; the GBL_STS of the SCI is cleared by the
  event layer, and `Pm1Cnt::release_lock` writes GBL_RLS).
- A PCI_Config region carries the _ADRs from its device up to the host
  bridge (PNP0A03/PNP0A08) and the bridge _SEG and _BBN.
- A space accesses fault until `Machine::connect(aml, space)` marks its
  handler ready; `connect` runs _REG(space, 1) in every scope that holds a
  region of the space, and reports the _REGs that faulted.
- A region or buffer field a method defines resolves then, in the method
  frame, so its arguments are in scope; it is gone when the method returns.
- Load (from a region, a field or a buffer), LoadTable (by signature and
  OEM ids, under RootPathString, with ParameterData stored) and Unload; what
  a loaded table defines outlives the method that loaded it.
