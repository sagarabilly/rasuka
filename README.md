# Rasuka (Rust Kaiseki)
Rasuka is a command-line application designed to help you analyze data by generating visualizations and performing descriptive statistics. Since rust performs faster than python, it will be time efficient for quickly analyzing data. Point it at a CSV file and it can make scatter plots, bar charts, histograms, line charts, box plots, correlation heatmaps, or just print a summary of the data.

This is the first Rust program I made, and it’s a project I created to learn and explore the Rust programming language.
It is a work in progress, and I welcome contributions, feedback, or suggestions as I am still new in rust programming.

# Features
Scatter: two numeric columns against each other, can be colored by a category and can draw a fit line for each group. <br>
Bar: counts how many rows each category has (stacked by another column if you want), or the average of a numeric column per category. <br>
Histogram: distribution of a numeric column, the number of bins is picked from the data unless you set it. <br>
Line: y over x, one line per group. If an x value appears more than once, the y values are averaged. <br>
Box: spread of a numeric column, optionally one box per category. <br>
Corr: correlation heatmap between all the numeric columns. <br>
Describe: count, mean, std, min, quartiles and max for the numeric columns, printed in the terminal. <br>

Plots are saved as .svg by default. If you give `-o` a file name ending in .png you get a png instead.

# Installation
1. Clone this repository to your local machine:<br>
```git clone https://github.com/sagarabilly/rasuka.git```

2. Change to the project directory:<br>
```cd rasuka```

3. Build the application using Cargo (Rust's package manager and build system):<br>
```cargo build --release```

4. Run the application:<br>
```cargo run --release -- scatter path/to/your/data.csv -x column_x -y column_y```

# Usage
Every command takes the CSV file first, then the columns:

```
rasuka scatter  <file> -x <col> -y <col> [--hue <col>] [--fit]
rasuka bar      <file> -x <col> [-y <col>] [--hue <col>]
rasuka hist     <file> -x <col> [--hue <col>] [--bins <n>]
rasuka line     <file> -x <col> -y <col> [--hue <col>]
rasuka box      <file> -y <col> [-x <col>]
rasuka corr     <file> [columns...]
rasuka describe <file> [columns...]
```

All the plot commands also accept:<br>
`-o, --output <file>`: where to save it (.svg or .png)<br>
`--title <text>`: use your own title<br>
`--size <WxH>`: image size, default 1200x800<br>

Run `rasuka <command> --help` for the details of each one.

# Examples
There are some sample datasets in the `data/` folder you can play with (iris, tips, flights and penguins, taken from the [seaborn-data](https://github.com/mwaskom/seaborn-data) repo). The pictures below were made with these commands.

```cargo run -- scatter data/iris.csv -x petal_length -y petal_width --hue species --fit -o scatter.png```

![scatter](example_result/scatter.png)

```cargo run -- bar data/tips.csv -x day --hue time -o bar.png```

![bar](example_result/bar.png)

```cargo run -- bar data/tips.csv -x day -y total_bill --hue sex -o bar-mean.png```

![bar mean](example_result/bar-mean.png)

```cargo run -- hist data/penguins.csv -x flipper_length_mm --hue species -o hist.png```

![histogram](example_result/hist.png)

```cargo run -- line data/flights.csv -x year -y passengers --hue month -o line.png```

![line](example_result/line.png)

```cargo run -- box data/penguins.csv -y body_mass_g -x species -o box.png```

![box](example_result/box.png)

```cargo run -- corr data/penguins.csv -o corr.png```

![correlation](example_result/corr.png)

```cargo run -- describe data/penguins.csv```

```
        bill_length_mm  bill_depth_mm  flipper_length_mm  body_mass_g
count              342            342                342          342
mean            43.922         17.151            200.915     4201.754
std              5.460          1.975             14.062      801.955
min             32.100         13.100            172.000     2700.000
25%             39.225         15.600            190.000     3550.000
50%             44.450         17.300            197.000     4050.000
75%             48.500         18.700            213.000     4750.000
max             59.600         21.500            231.000     6300.000
```

Empty cells (and things like NA) are skipped, so missing data won't break anything.

# Contributing
Feel free to open issues or submit pull requests if you have suggestions or improvements.<br>
Since this is my first Rust project and it is a simple one, any feedback would be greatly appreciated!

License
Distributed under the MIT License. See LICENSE for more information.
