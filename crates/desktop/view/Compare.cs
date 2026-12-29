using System;
using System.Windows;
using System.Windows.Automation;
using System.Windows.Controls;
using D = System.Collections.Generic.Dictionary<string,object>;

namespace RustDeck {
public partial class View {
    // Keep the first profile at the leading edge in either reading direction.
    FrameworkElement ComparisonRow(D item) {
        var comparison=Obj(item,"comparison");
        var grid=GridOf(-2,-1,-1);
        grid.RowDefinitions.Add(new RowDefinition{Height=GridLength.Auto});
        grid.RowDefinitions.Add(new RowDefinition{Height=GridLength.Auto});
        var outer=new Border{Child=grid,Padding=new Thickness(15,compact?6:11,15,compact?6:11)};
        var id=S(item,"id");
        anchors[id]=outer;
        AutomationProperties.SetAutomationId(outer,id);
        var label=new StackPanel{VerticalAlignment=VerticalAlignment.Center};
        label.Children.Add(Txt(S(item,"title"),14,"ink",true));
        if(S(item,"sub")!=""){
            var target=Txt(S(item,"sub"),12,"muted");
            if(B(comparison,"literalTarget"))target.Text=S(item,"sub");
            label.Children.Add(target);
        }
        Put(grid,label);
        var cells=new StackPanel[2];
        for(int i=0;i<2;i++){
            string key=i==0?"a":"b";
            var cell=new StackPanel{VerticalAlignment=VerticalAlignment.Center};
            cell.Children.Add(Txt(i==0?T("Profile A","پروفایل اول"):T("Profile B","پروفایل دوم"),12,"muted"));
            string value=S(comparison,key);
            bool missing=value=="";
            if(missing)value=T("Not included","در پروفایل نیست");
            cell.Children.Add(Txt(value,14,missing?"muted":B(comparison,"different")?"accent":"ink",!missing));
            cells[i]=cell;
            Put(grid,cell,i+1);
        }
        Action<double> adapt=width=>{
            bool narrow=width<500*scale;
            grid.ColumnDefinitions[0].Width=new GridLength(narrow?1:2,GridUnitType.Star);
            grid.ColumnDefinitions[2].Width=new GridLength(narrow?0:1,GridUnitType.Star);
            Grid.SetColumnSpan(label,narrow?2:1);
            for(int i=0;i<2;i++){
                Grid.SetColumn(cells[i],narrow?i:i+1);
                Grid.SetRow(cells[i],narrow?1:0);
                cells[i].Margin=new Thickness(narrow&&i==0?0:10,narrow?8:0,0,0);
            }
        };
        adapt(0);
        grid.SizeChanged+=(o,e)=>adapt(e.NewSize.Width);
        return outer;
    }
}
}
