using System;
using System.Collections.Generic;
using System.Linq;
using System.Text;
using System.Threading.Tasks;

namespace FFmpegUI.Models
{
    public class Bitrate
    {
        public int Value { get; set; }
        public string Display => Value == 0 ? "Copy" : $"{Value}";

        public Bitrate(int value)
        {
            Value = value;
        }
    }
}
