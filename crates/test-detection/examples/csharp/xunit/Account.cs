namespace Auth;

/// <summary>An account that locks after three wrong passwords.</summary>
public class Account(string password)
{
    public const int MaxAttempts = 3;

    private int failedAttempts;

    public bool IsLocked => failedAttempts >= MaxAttempts;

    public bool SignIn(string attempt)
    {
        if (IsLocked)
        {
            return false;
        }
        if (attempt == password)
        {
            failedAttempts = 0;
            return true;
        }
        failedAttempts++;
        return false;
    }

    public async Task<bool> SignInAsync(string attempt)
    {
        await Task.Yield();
        return SignIn(attempt);
    }
}

public interface IAccountStore
{
    void Save(string name, Account account);

    Account? Find(string name);
}

public class MemoryAccountStore : IAccountStore
{
    private readonly Dictionary<string, Account> accounts = [];

    public void Save(string name, Account account) => accounts[name] = account;

    public Account? Find(string name) => accounts.GetValueOrDefault(name);
}

public class SortedAccountStore : IAccountStore
{
    private readonly SortedList<string, Account> accounts = [];

    public void Save(string name, Account account) => accounts[name] = account;

    public Account? Find(string name) => accounts.GetValueOrDefault(name);
}
