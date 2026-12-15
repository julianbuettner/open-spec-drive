using Xunit;

namespace Auth.Tests;

// The other part of `AccountTests`, in a file-scoped namespace.
public partial class AccountTests
{
    public class WhenLocked
    {
        private readonly Account account = TestLockedAccount();

        [Fact]
        public void RejectsThePassword()
        {
            Assert.False(account.SignIn("secret"));
        }

        public class AndAskedAgain
        {
            [Fact]
            public async Task Auth_007_StaysLocked()
            {
                Assert.False(await TestLockedAccount().SignInAsync("secret"));
            }
        }
    }
}
