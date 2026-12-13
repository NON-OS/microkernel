// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later
//
// The program of the .NET probe (README.md): output, a generic list, an
// exception thrown and caught (the unwinder of the runtime) and a full
// collection by the GC, each with a line of hello.expected.
using System;
using System.Collections.Generic;

static class Hello
{
    static int Main()
    {
        Console.WriteLine("hello from .NET");
        var squares = new List<int>();
        for (int i = 1; i <= 5; i++)
            squares.Add(i * i);
        Console.WriteLine("squares " + string.Join(",", squares));
        try
        {
            throw new InvalidOperationException("caught");
        }
        catch (InvalidOperationException e)
        {
            Console.WriteLine("exception " + e.Message);
        }
        GC.Collect();
        Console.WriteLine("gc done");
        return 0;
    }
}
