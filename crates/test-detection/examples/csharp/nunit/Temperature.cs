namespace Thermo;

/// <summary>Conversions between degrees Celsius and Fahrenheit.</summary>
public static class Temperature
{
    public static double ToFahrenheit(double celsius) => celsius * 9 / 5 + 32;

    public static double ToCelsius(double fahrenheit) => (fahrenheit - 32) * 5 / 9;

    public static bool IsFreezing(double celsius) => celsius <= 0;

    public static async Task<double> ReadSensorAsync(double celsius)
    {
        await Task.Yield();
        return celsius;
    }
}

public interface IThermometer
{
    double Read();
}

public class FixedThermometer(double celsius) : IThermometer
{
    public double Read() => celsius;
}

public class AveragingThermometer(params double[] readings) : IThermometer
{
    public double Read() => readings.Average();
}
