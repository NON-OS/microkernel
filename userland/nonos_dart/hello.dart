// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later
//
// The first Dart program of NONOS, compiled ahead and linked with the
// runtime (build.sh): classes and generics, closures, collections, an
// exception, BigInt, a garbage collected loop and a timer of dart:async,
// which runs through the message loop of main.cc.
import 'dart:async';

class Box<T extends Comparable<T>> {
  final List<T> items = [];
  void add(T item) => items.add(item);
  List<T> sorted() => [...items]..sort();
}

int fib(int n) => n < 2 ? n : fib(n - 1) + fib(n - 2);

Future<void> main() async {
  print('hello from Dart');
  final box = Box<String>()..add('pear')..add('apple')..add('fig');
  print('sorted: ${box.sorted().join(', ')}');
  final squares = {for (var i = 1; i <= 5; i++) i: i * i};
  print('squares: $squares');
  print('fib(25) = ${fib(25)}');
  print('2^100 = ${BigInt.two.pow(100)}');
  try {
    throw StateError('caught');
  } on StateError catch (e) {
    print('error: ${e.message}');
  }
  var kept = 0;
  for (var i = 0; i < 200000; i++) {
    final list = List<int>.filled(16, i);
    kept += list.last & 1;
  }
  print('allocated, odd: $kept');
  await Future<void>.delayed(const Duration(milliseconds: 10));
  print('timer fired');
}
