using Xunit;

namespace Auth.Tests;

// The runner lists its tests once for each class that derives from it.
public abstract class AccountStoreTests
{
    protected abstract IAccountStore CreateStore();

    [Fact]
    public void FindsASavedAccount()
    {
        var store = CreateStore();
        var account = new Account("secret");
        store.Save("ada", account);
        Assert.Same(account, store.Find("ada"));
    }

    [Fact]
    public void FindsNoUnknownAccount()
    {
        Assert.Null(CreateStore().Find("bob"));
    }
}

public class MemoryAccountStoreTests : AccountStoreTests
{
    protected override IAccountStore CreateStore() => new MemoryAccountStore();
}

public class SortedAccountStoreTests : AccountStoreTests
{
    protected override IAccountStore CreateStore() => new SortedAccountStore();
}
