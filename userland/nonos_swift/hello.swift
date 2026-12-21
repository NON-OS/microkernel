// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later
//
// swift-hello: one Embedded Swift program of the parts the embedded
// standard library carries (classes with reference counting, generics,
// closures, String with Unicode, an enum with payloads, floating point),
// built by build.sh for NONOS; its output is hello.expected. Dictionary and
// Set are left out: their hashing seeds itself from arc4random_buf, which
// the stock musl of the Linux reference (test/hello.sh) does not have.

final class Counter {
  var count = 0
  let name: String
  init(_ name: String) { self.name = name }
  deinit { print("\(name) freed at \(count)") }
  func add(_ n: Int) { count += n }
}

enum Shape {
  case square(Int)
  case rect(Int, Int)
  var area: Int {
    switch self {
    case .square(let s): return s * s
    case .rect(let w, let h): return w * h
    }
  }
}

func largest<T: Comparable>(_ items: [T]) -> T? {
  var best: T? = nil
  for item in items where best == nil || item > best! {
    best = item
  }
  return best
}

func run() {
  let counter = Counter("counter")
  let steps = [3, 1, 4, 1, 5, 9, 2, 6]
  steps.forEach { counter.add($0) }
  print("sum \(counter.count), largest \(largest(steps) ?? 0)")
  let word = "Grüße, NONOS"
  print("\(word) has \(word.count) characters and \(word.utf8.count) bytes")
  let shapes: [Shape] = [.square(3), .rect(2, 5), .square(1)]
  print("area \(shapes.reduce(0) { $0 + $1.area })")
  let half = Double(counter.count) / 2
  print(half > 15.4 && half < 15.6 ? "half 15.5" : "half wrong")
}

run()
