global using System.Text;
using static System.Math;
using Xunit;

namespace Shop.Tests;

public sealed record Item(string Name, decimal Price);

public readonly record struct Money(decimal Amount, string Currency = "EUR");

file sealed class Clock(DateTimeOffset now)
{
    public DateTimeOffset Now { get; } = now;
}

public class CartTests(ITestOutputHelper output) : IAsyncLifetime
{
    private readonly List<Item> _items = [];
    private static readonly int[] Primes = [2, 3, 5, .. Others()];
    public required string Owner { get; init; }

    [Fact(DisplayName = "Adds an item", Timeout = 1_000)]
    [Trait("Category", "fast")]
    public async Task Cart_001_AddsAnItem()
    {
        var json = """
            { "name": "apple", "price": 1.5 }
            """;
        var total = $$"""{"total": {{_items.Count}}}""";
        await using var scope = new AsyncScope();
        await foreach (var item in Items()) { output.WriteLine($"{item.Name,-10}: {item.Price:C}"); }
        object o = new Item("a", 1m);
        var message = o switch
        {
            Item { Price: > 10 and < 100 } i => $"mid {i.Name}",
            null => throw new ArgumentNullException(nameof(o)),
            _ => "other",
        };
        if (Primes is [2, .., var last]) { output.WriteLine(last.ToString()); }
        var query = from i in _items where i.Price > 1 orderby i.Name select i.Name;
        var add = (int a, int b = 1) => a + b;
        string? maybe = null;
        var (x, y) = (1, maybe!);
        Item copy = new("b", 2m) with { Price = 3m };
        Assert.Empty(_items);
    }

    [Theory]
    [InlineData(1, 2)]
    [MemberData(nameof(Data))]
    public void Cart_002_Doubles<T>(T input, int expected) where T : INumber<T>
    {
#pragma warning disable CS0168
        int unused;
#pragma warning restore CS0168
#if NET8_0_OR_GREATER
        var set = Primes.ToFrozenSet();
#else
        var set = new HashSet<int>(Primes);
#endif
        Assert.Equal(expected, int.CreateChecked(input) * 2);
    }

    public static IEnumerable<object[]> Data => [[1, 2], [3, 6]];

    public Task InitializeAsync() => Task.CompletedTask;
    public Task DisposeAsync() => Task.CompletedTask;

    #region Helpers
    private static async IAsyncEnumerable<Item> Items() { yield return new Item("a", 1); await Task.Yield(); }
    private static IEnumerable<int> Others() { yield break; }
    #endregion
}
