using Microsoft.VisualStudio.TestTools.UnitTesting;

[assembly: Parallelize]

namespace Inventory.Tests
{
    [TestClass]
    public partial class StockTests
    {
        [TestMethod]
        public void AddsAnItem()
        {
            var stock = new Stock();
            stock.Add("pen", 3);
            Assert.AreEqual(3, stock.CountOf("pen"));
        }

        [TestMethod]
        public async Task Inv_004_CountsAsync()
        {
            var stock = new Stock();
            stock.Add("pen", 2);
            Assert.AreEqual(2, await stock.CountOfAsync("pen"));
        }

        [TestMethod]
        [DataRow(1, true)]
        [DataRow(5, false)]
        [DataRow(3, true, DisplayName = "takes all there is")]
        public void Takes(int count, bool taken)
        {
            var stock = new Stock();
            stock.Add("pen", 3);
            Assert.AreEqual(taken, stock.Take("pen", count));
        }

        public static IEnumerable<int> InvalidCounts => [0, -1];

        [TestMethod]
        [DynamicData(nameof(InvalidCounts))]
        public void RejectsAnInvalidCount(int count)
        {
            Assert.ThrowsExactly<ArgumentOutOfRangeException>(() => new Stock().Add("pen", count));
        }

#pragma warning disable MSTEST0044 // The older name of `TestMethod` for rows.
        [DataTestMethod]
        [DataRow("pen")]
        public void CountsNothingOfAnUnknownItem(string item)
        {
            Assert.AreEqual(0, new Stock().CountOf(item));
        }
#pragma warning restore MSTEST0044

        [TestMethod]
        [Ignore("returns are not written yet")]
        public void TakesBackAReturn()
        {
        }

        [TestMethod(DisplayName = "a new stock is empty")]
        public void StartsEmpty()
        {
            Assert.AreEqual(0, new Stock().CountOf("pen"));
        }

        [Microsoft.VisualStudio.TestTools.UnitTesting.TestMethod]
        public void WithTheNamespace()
        {
        }

        [TestMethodAttribute]
        public void WithTheSuffix()
        {
        }

        [global::Microsoft.VisualStudio.TestTools.UnitTesting.TestMethod]
        public void WithTheGlobalAlias()
        {
        }

        [TestMethod, TestCategory("slow")]
        public void InAnAttributeList()
        {
        }

        [TestMethod]
        [DataRow(
            "pen",
            2)]
        public async Task
            OverSeveralLines(
                string item,
                int count)
        {
            var stock = new Stock();
            stock.Add(item, count);
            Assert.AreEqual(count, await stock.CountOfAsync(item));
        }

        // [TestMethod]
        // public void InAComment() {}

        /* [TestMethod] public void InABlockComment() {} */

        private const string Text = "[TestMethod] public void InAString() {}";

        /// <summary>Named like a test, but without a test attribute.</summary>
        public static Stock TestStockWithPens()
        {
            var stock = new Stock();
            stock.Add(Text, 1);
            stock.Add("pen", 10);
            return stock;
        }

        [TestMethod]
        public void UsesAHelper()
        {
            Assert.AreEqual(10, TestStockWithPens().CountOf("pen"));
        }
    }
}
