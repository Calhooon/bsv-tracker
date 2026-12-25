# North star

**One true word for every transaction, from evidence alone, that any host can keep cheaply and act on without losing money.**

This crate is for the people who build the things that hold transactions: a wallet, an overlay engine, an application's server. Each of them has to answer "what happened to this payment?", and each answer moves money: a coin is offered, locked again or let go on the strength of it.

Winning looks like this. Two hosts with the same evidence give the same answer. A broadcaster's claim never passes for a proof. A reorganisation changes only the words whose proof it broke. A payment given up too early is heard when the network takes it. And a host pays for all of it with one small stored row a transaction and a header read, never a scan of the chain.

When two good things pull apart, the word being right comes ahead of its being quick, and a coin held too long comes ahead of a coin let go wrongly.
