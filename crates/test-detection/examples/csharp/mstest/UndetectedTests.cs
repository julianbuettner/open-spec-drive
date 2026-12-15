using System.Runtime.CompilerServices;
using Microsoft.VisualStudio.TestTools.UnitTesting;
using Check = Microsoft.VisualStudio.TestTools.UnitTesting.TestMethodAttribute;

namespace Inventory.Tests;

/// <summary>A test attribute of this project: only the compiled assembly says that it
/// derives from <see cref="TestMethodAttribute"/>.</summary>
public sealed class SlowTestMethodAttribute(
    [CallerFilePath] string callerFilePath = "",
    [CallerLineNumber] int callerLineNumber = -1)
    : TestMethodAttribute(callerFilePath, callerLineNumber)
{
}

[TestClass]
public class UndetectedTests
{
    [SlowTestMethod]
    public void WithADerivedAttribute()
    {
    }

    // `TestMethod` under the name of an alias.
    [Check]
    public void WithAnAlias()
    {
    }
}
