using NUnit.Framework;

namespace Thermo.Tests;

// The other part of `TemperatureTests`, in a file-scoped namespace.
public partial class TemperatureTests
{
    public class BelowZero
    {
        [Test]
        public void IsFreezing()
        {
            Assert.That(Temperature.IsFreezing(-1), Is.True);
        }

        public class InFahrenheit
        {
            [Test]
            public void Temp_005_IsBelowThirtyTwo()
            {
                Assert.That(Temperature.ToFahrenheit(-1), Is.LessThan(32));
            }
        }
    }
}
