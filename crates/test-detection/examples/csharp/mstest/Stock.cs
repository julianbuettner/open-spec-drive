namespace Inventory;

/// <summary>The stock of a warehouse: how many of each item it holds.</summary>
public class Stock
{
    private readonly Dictionary<string, int> counts = [];

    public int CountOf(string item) => counts.GetValueOrDefault(item);

    public void Add(string item, int count)
    {
        ArgumentOutOfRangeException.ThrowIfNegativeOrZero(count);
        counts[item] = CountOf(item) + count;
    }

    public bool Take(string item, int count)
    {
        if (CountOf(item) < count)
        {
            return false;
        }
        counts[item] = CountOf(item) - count;
        return true;
    }

    public async Task<int> CountOfAsync(string item)
    {
        await Task.Yield();
        return CountOf(item);
    }
}

public interface IStockStore
{
    void Save(Stock stock);

    Stock? Load();
}

public class MemoryStockStore : IStockStore
{
    private Stock? saved;

    public void Save(Stock stock) => saved = stock;

    public Stock? Load() => saved;
}

public class LatestStockStore : IStockStore
{
    private readonly Stack<Stock> saved = [];

    public void Save(Stock stock) => saved.Push(stock);

    public Stock? Load() => saved.TryPeek(out var stock) ? stock : null;
}
