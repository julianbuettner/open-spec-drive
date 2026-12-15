using Microsoft.VisualStudio.TestTools.UnitTesting;
using NUnit.Framework;

namespace Calculator.Tests
{
    [TestFixture, Parallelizable(ParallelScope.All)]
    public class NUnitTests
    {
        private static object[] Cases = { new object[] { 1 } };

        [SetUp] public void Init() { }

        [TestCase(1, 2, ExpectedResult = 3, TestName = "Adds {0}")]
        [TestCase(2, 2, ExpectedResult = 4)]
        public int Adds(int a, int b) => a + b;

        [Test, Category("slow"), Retry(3)]
        public void Waits([Values(1, 2)] int x, [Range(1, 3)] int y)
        {
            Assert.That(x, Is.GreaterThan(0).And.LessThan(5));
        }

        [TestCaseSource(nameof(Cases))]
        public void FromSource(int n) { }
    }

    [TestClass]
    public sealed class MsTests
    {
        public TestContext TestContext { get; set; } = null!;

        [ClassInitialize] public static void Setup(TestContext _) { }

        [TestMethod("Shown name")]
        [Timeout(1000), TestCategory("x")]
        public void Shows() { }

        [DataTestMethod]
        [DataRow(1, "a")]
        [DataRow(2, "b", DisplayName = "two")]
        public void Rows(int n, string s) { }

        [TestMethod, ExpectedException(typeof(InvalidOperationException))]
        public async ValueTask Throws() => await ValueTask.CompletedTask;
    }
}
