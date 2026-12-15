using Xunit;

namespace Auth.Tests
{
    public partial class AccountTests
    {
        [Fact]
        public void SignsInWithThePassword()
        {
            Assert.True(new Account("secret").SignIn("secret"));
        }

        [Fact]
        public async Task Auth_003_LocksAfterThreeAttempts()
        {
            var account = new Account("secret");
            for (var i = 0; i < Account.MaxAttempts; i++)
            {
                Assert.False(await account.SignInAsync("wrong"));
            }
            Assert.True(account.IsLocked);
        }

        [Theory]
        [InlineData("")]
        [InlineData("Secret")]
        public void RejectsAWrongPassword(string attempt)
        {
            Assert.False(new Account("secret").SignIn(attempt));
        }

        public static TheoryData<int> AttemptsBelowTheLimit => [1, 2];

        [Theory]
        [MemberData(nameof(AttemptsBelowTheLimit))]
        public void StaysOpenBelowTheLimit(int attempts)
        {
            var account = new Account("secret");
            for (var i = 0; i < attempts; i++)
            {
                account.SignIn("wrong");
            }
            Assert.False(account.IsLocked);
        }

        [Fact(Skip = "the reset by email is not written yet")]
        public void ResetsByEmail()
        {
        }

        [Fact(Explicit = true)]
        public void RunsOnlyWhenAskedFor()
        {
        }

        [Fact(DisplayName = "a new account is open")]
        public void StartsOpen()
        {
            Assert.False(new Account("secret").IsLocked);
        }

        [Xunit.Fact]
        public void WithTheNamespace()
        {
        }

        [FactAttribute]
        public void WithTheSuffix()
        {
        }

        [global::Xunit.Fact]
        public void WithTheGlobalAlias()
        {
        }

        [Fact, Trait("Category", "slow")]
        public void InAnAttributeList()
        {
        }

        [Theory]
        [InlineData(
            "secret",
            true)]
        public async Task
            OverSeveralLines(
                string attempt,
                bool signedIn)
        {
            Assert.Equal(signedIn, await new Account("secret").SignInAsync(attempt));
        }

        // [Fact]
        // public void InAComment() {}

        /* [Fact] public void InABlockComment() {} */

        private const string Text = "[Fact] public void InAString() {}";

        /// <summary>Named like a test, but without a test attribute.</summary>
        public static Account TestLockedAccount()
        {
            var account = new Account("secret");
            for (var i = 0; i < Account.MaxAttempts; i++)
            {
                account.SignIn(Text);
            }
            return account;
        }

        [Fact]
        public void UsesAHelper()
        {
            Assert.True(TestLockedAccount().IsLocked);
        }
    }
}
