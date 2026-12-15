using Microsoft.VisualStudio.TestTools.UnitTesting;

namespace Inventory.Tests;

// The other part of `StockTests`, in a file-scoped namespace.
public partial class StockTests
{
    [TestClass]
    public class WhenEmpty
    {
        [TestMethod]
        public void TakesNothing()
        {
            Assert.IsFalse(new Stock().Take("pen", 1));
        }

        [TestClass]
        public class AndAskedAgain
        {
            [TestMethod]
            public void Inv_007_StillTakesNothing()
            {
                Assert.IsFalse(new Stock().Take("pen", 1));
            }
        }
    }
}
