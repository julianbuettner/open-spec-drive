using System.Runtime.CompilerServices;
using Xunit;
using Check = Xunit.FactAttribute;

namespace Auth.Tests;

/// <summary>A test attribute of this project: only the compiled assembly says that it
/// derives from <see cref="FactAttribute"/>.</summary>
public sealed class SlowFactAttribute(
    [CallerFilePath] string? sourceFilePath = null,
    [CallerLineNumber] int sourceLineNumber = -1)
    : FactAttribute(sourceFilePath, sourceLineNumber)
{
}

public class UndetectedTests
{
    [SlowFact]
    public void WithADerivedAttribute()
    {
    }

    // `Fact` under the name of an alias.
    [Check]
    public void WithAnAlias()
    {
    }
}
