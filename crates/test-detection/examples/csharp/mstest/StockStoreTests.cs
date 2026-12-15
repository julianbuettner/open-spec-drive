using Microsoft.VisualStudio.TestTools.UnitTesting;

namespace Inventory.Tests;

// The runner lists its tests once for each class that derives from it.
public abstract class StockStoreTests
{
    protected abstract IStockStore CreateStore();

    [TestMethod]
    public void LoadsTheSavedStock()
    {
        var store = CreateStore();
        var stock = new Stock();
        store.Save(stock);
        Assert.AreSame(stock, store.Load());
    }

    [TestMethod]
    public void LoadsNothingBeforeASave()
    {
        Assert.IsNull(CreateStore().Load());
    }
}

[TestClass]
public class MemoryStockStoreTests : StockStoreTests
{
    protected override IStockStore CreateStore() => new MemoryStockStore();
}

[TestClass]
public class LatestStockStoreTests : StockStoreTests
{
    protected override IStockStore CreateStore() => new LatestStockStore();
}
