using NUnit.Framework;
using Check = NUnit.Framework.TestAttribute;

namespace Thermo.Tests;

/// <summary>A test attribute of this project: only the compiled assembly says that it
/// derives from <see cref="TestAttribute"/>.</summary>
public sealed class SlowTestAttribute : TestAttribute
{
}

public class UndetectedTests
{
    [SlowTest]
    public void WithADerivedAttribute()
    {
    }

    // `Test` under the name of an alias.
    [Check]
    public void WithAnAlias()
    {
    }
}
