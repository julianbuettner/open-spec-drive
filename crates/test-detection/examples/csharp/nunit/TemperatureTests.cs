using NUnit.Framework;

namespace Thermo.Tests
{
    public partial class TemperatureTests
    {
        [Test]
        public void ConvertsTheFreezingPoint()
        {
            Assert.That(Temperature.ToFahrenheit(0), Is.EqualTo(32));
        }

        [Test]
        public async Task Temp_002_ReadsTheSensor()
        {
            Assert.That(await Temperature.ReadSensorAsync(21), Is.EqualTo(21));
        }

        [TestCase(0, 32)]
        [TestCase(100, 212)]
        [TestCase(-40, -40, TestName = "the scales meet at minus forty")]
        public void Converts(double celsius, double fahrenheit)
        {
            Assert.That(Temperature.ToFahrenheit(celsius), Is.EqualTo(fahrenheit));
        }

        private static readonly double[] FreezingTemperatures = [-10, 0];

        [TestCaseSource(nameof(FreezingTemperatures))]
        public void Freezes(double celsius)
        {
            Assert.That(Temperature.IsFreezing(celsius), Is.True);
        }

        [Test]
        public void ConvertsBackAndForth([Values(-5, 37)] double celsius, [Values(1, 2)] int times)
        {
            var result = celsius;
            for (var i = 0; i < times; i++)
            {
                result = Temperature.ToCelsius(Temperature.ToFahrenheit(result));
            }
            Assert.That(result, Is.EqualTo(celsius).Within(1e-9));
        }

        [Datapoints]
        private static readonly double[] Readings = [-1.5, 25];

        [Theory]
        public void RoundTrips(double celsius)
        {
            Assert.That(Temperature.ToCelsius(Temperature.ToFahrenheit(celsius)), Is.EqualTo(celsius).Within(1e-9));
        }

        [Test, Ignore("Kelvin is not supported yet")]
        public void ConvertsToKelvin()
        {
        }

        [Test, Explicit("needs a real sensor")]
        public void ReadsARealSensor()
        {
        }

        [NUnit.Framework.Test]
        public void WithTheNamespace()
        {
        }

        [TestAttribute]
        public void WithTheSuffix()
        {
        }

        [global::NUnit.Framework.Test]
        public void WithTheGlobalAlias()
        {
        }

        [Test, Category("slow")]
        public void InAnAttributeList()
        {
        }

        [TestCase(
            212,
            100)]
        public async Task
            OverSeveralLines(
                double fahrenheit,
                double celsius)
        {
            Assert.That(await Temperature.ReadSensorAsync(Temperature.ToCelsius(fahrenheit)), Is.EqualTo(celsius));
        }

        // [Test]
        // public void InAComment() {}

        /* [Test] public void InABlockComment() {} */

        private const string Text = "[Test] public void InAString() {}";

        /// <summary>Named like a test, but without a test attribute.</summary>
        public static double TestBodyTemperature() => Text.Length > 0 ? 37 : 0;

        [Test]
        public void UsesAHelper()
        {
            Assert.That(Temperature.ToFahrenheit(TestBodyTemperature()), Is.EqualTo(98.6).Within(1e-9));
        }
    }
}
