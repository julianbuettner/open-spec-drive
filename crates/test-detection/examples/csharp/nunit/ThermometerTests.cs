using NUnit.Framework;

namespace Thermo.Tests;

// The runner lists its tests once for each class that derives from it.
public abstract class ThermometerTests
{
    protected abstract IThermometer CreateThermometer(double celsius);

    [Test]
    public void ReadsTheTemperature()
    {
        Assert.That(CreateThermometer(20).Read(), Is.EqualTo(20));
    }

    [TestCase(-3)]
    public void ReadsBelowZero(double celsius)
    {
        Assert.That(CreateThermometer(celsius).Read(), Is.EqualTo(celsius));
    }
}

public class FixedThermometerTests : ThermometerTests
{
    protected override IThermometer CreateThermometer(double celsius) => new FixedThermometer(celsius);
}

public class AveragingThermometerTests : ThermometerTests
{
    protected override IThermometer CreateThermometer(double celsius) =>
        new AveragingThermometer(celsius - 1, celsius + 1);
}
